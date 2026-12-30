use std::any::Any;
use std::any::TypeId;
use std::collections::HashMap;
use std::rc::Rc;

use material3_render::{Affine, Color, Point, Recording, Rect, Size};
use smallvec::SmallVec;

use crate::back::BackHandler;
use crate::hinge::Hinge;
use crate::input::Input;
use crate::layout::{
    Align, Axis, Constraints, Intrinsic, MeasureCx, Policy, intrinsic_box, intrinsic_linear,
    measure_box, measure_linear,
};
use crate::modifier::{Bounds, Mod, Modifier, ParentData};
use crate::popup::Popup;
use crate::state::{self, Observer, Phase, State, Val, observe, untracked};
use crate::tasks::Tasks;
use crate::text::{Fonts, TextLayout, TextPart, TextSpec};
use crate::ui::Ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct NodeId {
    index: u32,
    generation: u32,
}

impl NodeId {
    pub const NONE: Self = Self { index: u32::MAX, generation: 0 };

    pub fn to_u64(self) -> u64 {
        (self.generation as u64) << 32 | self.index as u64
    }

    pub fn from_u64(id: u64) -> Self {
        Self { index: id as u32, generation: (id >> 32) as u32 }
    }
}

pub(crate) trait Remembered: Any {
    fn leave(&mut self, _core: &mut Core) {}

    fn dispose(self: Box<Self>) {}
}

pub(crate) struct Slot {
    pub key: u64,
    pub value: Box<dyn Remembered>,
}

pub(crate) type Locals = Vec<(TypeId, Rc<dyn Any>)>;

#[derive(PartialEq)]
pub(crate) struct TouchTargets(pub f32);

pub(crate) struct Scope {
    pub content: Rc<dyn Fn(&mut Ui<'_>)>,
    pub locals: Locals,
    pub rtl: bool,
    pub dirty: bool,
    pub item: Option<(Rc<dyn Fn(&mut Ui<'_>, usize)>, usize)>,
}

pub(crate) struct TextNode {
    pub spec: TextSpec,
    pub color: Val<Color>,
    pub layout: Option<LaidOut>,
    pub probe: Option<LaidOut>,
    pub widths: Option<(f32, f32)>,
}

type LaidOut = ([f32; 3], Rc<TextLayout>);

impl TextNode {
    pub fn new(spec: TextSpec, color: Val<Color>) -> Self {
        Self { spec, color, layout: None, probe: None, widths: None }
    }

    fn restyle(&mut self) {
        let Some(style) = self.spec.live_style.as_ref().map(Val::get) else { return };
        if style != self.spec.style {
            self.spec.style = style;
            (self.layout, self.probe, self.widths) = (None, None, None);
        }
    }

    fn known(&self, [min, max, height]: [f32; 3]) -> Option<&LaidOut> {
        let is_fixed = self.spec.auto_size.is_none();
        [&self.layout, &self.probe].into_iter().flatten().find(|([lo, hi, high], layout)| {
            let still_fits = self.spec.align == crate::text::TextAlign::Start
                && max <= *hi
                && max >= layout.size().width
                && layout.line_count() == 1;
            *lo == min && (*hi == max || is_fixed && still_fits) && (is_fixed || *high == height)
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Reported {
    Place(Rect),
    Text(u64),
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Level {
    pub size: Size,
    pub offset: Point,
}

pub(crate) struct Node {
    generation: u32,
    pub key: u64,
    pub parent: NodeId,
    pub children: Vec<NodeId>,
    pub flat: Rc<[NodeId]>,
    pub slots: Vec<Slot>,
    pub scope: Option<Box<Scope>>,
    pub policy: Policy,
    pub mods: Rc<[Mod]>,
    pub data: ParentData,
    pub z: Option<Val<f32>>,
    pub rtl: bool,
    pub text: Option<Box<TextNode>>,
    pub popup: Option<Rc<Popup>>,

    pub dirty: bool,
    pub left_out: bool,
    pub constraints: Option<Constraints>,
    pub size: Size,
    pub position: Point,
    pub levels: SmallVec<[Level; 3]>,
    pub reported: Vec<Option<Reported>>,
    pub recording: Option<Box<Recording>>,
}

impl Node {
    fn new(generation: u32, key: u64, parent: NodeId) -> Self {
        Self {
            generation,
            key,
            parent,
            children: Vec::new(),
            flat: Rc::new([]),
            slots: Vec::new(),
            scope: None,
            policy: Policy::Group,
            mods: Rc::new([]),
            data: ParentData::default(),
            z: None,
            rtl: false,
            text: None,
            popup: None,
            dirty: true,
            left_out: false,
            constraints: None,
            size: Size::ZERO,
            position: Point::ZERO,
            levels: SmallVec::new(),
            reported: Vec::new(),
            recording: None,
        }
    }

    pub fn is_inert(&self) -> bool {
        self.mods.iter().any(|m| matches!(m, Mod::Inert(inert) if untracked(|| inert.get())))
    }

    pub fn is_laid_out(&self) -> bool {
        !self.levels.is_empty() && !self.left_out
    }

    pub fn is_group(&self) -> bool {
        matches!(self.policy, Policy::Group)
    }

    pub fn level_size(&self, level: usize) -> Size {
        self.levels.get(level).map_or(self.size, |l| l.size)
    }
}

pub(crate) struct Frame {
    pub node: NodeId,
    pub salt: u64,
    pub next_child: usize,
    pub next_slot: usize,
    pub changed: bool,
}

impl Frame {
    pub fn new(node: NodeId) -> Self {
        Self { node, salt: 0, next_child: 0, next_slot: 0, changed: false }
    }
}

pub(crate) struct Watcher {
    generation: u32,
    run: Option<Rc<dyn Fn()>>,
}

pub(crate) struct Core {
    pub id: u32,
    nodes: Vec<Option<Node>>,
    generations: Vec<u32>,
    free: Vec<u32>,
    pub root: NodeId,
    pub frames: Vec<Frame>,
    pub locals: Locals,
    pub rtl: bool,
    pub popups: Vec<NodeId>,
    pub backs: Vec<BackHandler>,
    pub status_bars: Vec<State<bool>>,
    pub reporters: Vec<NodeId>,
    pub watchers: Vec<Watcher>,
    free_watchers: Vec<u32>,
    pub effects: Vec<Box<dyn FnOnce()>>,
    pub left: Vec<Box<dyn Remembered>>,
    pub fonts: Fonts,
    pub scale: f32,
    pub window: State<Size>,
    pub covered: State<[f32; 4]>,
    pub hinges: State<Rc<[Hinge]>>,
    pub needs_draw: bool,
    pub redraw_at: Option<f64>,
    pub has_recordings: bool,
    pub is_fleeting: bool,
    pub dirty_scopes: Vec<NodeId>,
    pub laying_out: Option<NodeId>,
    pub items: HashMap<(NodeId, u64), NodeId>,
    pub clock: State<f64>,
    pub now: f64,
    pub input: Input,
    pub tasks: Tasks,
}

impl Core {
    pub fn new(id: u32) -> Self {
        let mut core = Self {
            id,
            nodes: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
            root: NodeId::NONE,
            frames: Vec::new(),
            locals: Vec::new(),
            rtl: false,
            popups: Vec::new(),
            backs: Vec::new(),
            status_bars: Vec::new(),
            reporters: Vec::new(),
            watchers: Vec::new(),
            free_watchers: Vec::new(),
            effects: Vec::new(),
            left: Vec::new(),
            fonts: Fonts::new(),
            scale: 1.0,
            window: State::new(Size::ZERO),
            covered: State::new([0.0; 4]),
            hinges: State::new(Rc::new([])),
            needs_draw: true,
            redraw_at: None,
            has_recordings: false,
            is_fleeting: false,
            dirty_scopes: Vec::new(),
            laying_out: None,
            items: HashMap::new(),
            clock: State::new(0.0),
            now: 0.0,
            input: Input::default(),
            tasks: Tasks::default(),
        };
        core.root = core.create(0, NodeId::NONE);
        core.node_mut(core.root).policy = Policy::Box(Align::TOP_START, false);
        core
    }

    pub fn create(&mut self, key: u64, parent: NodeId) -> NodeId {
        let index = self.free.pop().unwrap_or_else(|| {
            self.nodes.push(None);
            self.generations.push(0);
            self.nodes.len() as u32 - 1
        });
        let generation = self.generations[index as usize];
        self.nodes[index as usize] = Some(Node::new(generation, key, parent));
        NodeId { index, generation }
    }

    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.index as usize)?.as_ref().filter(|n| n.generation == id.generation)
    }

    pub fn node(&self, id: NodeId) -> &Node {
        self.get(id).expect("node exists")
    }

    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        self.nodes[id.index as usize].as_mut().expect("node exists")
    }

    pub fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.nodes.iter_mut().flatten()
    }

    pub fn dispose(&mut self, id: NodeId) {
        let Some(node) = self.nodes[id.index as usize].take() else { return };
        if node.scope.is_some_and(|scope| scope.item.is_some()) {
            self.items.remove(&(node.parent, node.key));
        }
        for child in node.children {
            self.dispose(child);
        }
        self.forget_drawing(node.parent);
        self.leave_slots(node.slots);
        self.generations[id.index as usize] += 1;
        self.free.push(id.index);
        if node.popup.is_some() {
            self.popups.retain(|&p| p != id);
        }
        state::retire(self.id, id);
        self.needs_draw = true;
    }

    pub fn leave_slots(&mut self, slots: Vec<Slot>) {
        for mut slot in slots.into_iter().rev() {
            slot.value.leave(self);
            self.left.push(slot.value);
        }
    }

    pub fn run_effects(&mut self) -> bool {
        let (effects, left) = (std::mem::take(&mut self.effects), std::mem::take(&mut self.left));
        let is_idle = effects.is_empty() && left.is_empty();
        effects.into_iter().for_each(|effect| effect());
        left.into_iter().for_each(Remembered::dispose);
        !is_idle
    }

    pub fn configure(&mut self, id: NodeId, modifier: Modifier, policy: Policy) {
        let rtl = self.rtl;
        let Modifier { mut mods, data, z } = modifier;
        for m in &mut mods {
            if let (Mod::TouchTarget(size), Some(least)) = (m, self.local::<TouchTargets>()) {
                *size = least.0;
            }
        }
        let node = self.node_mut(id);
        let relayout = node.rtl != rtl
            || node.policy != policy
            || node.mods.len() != mods.len()
            || node.mods.iter().zip(&mods).any(|(old, new)| old.changes_layout(new));
        let relocate = node.data != data;
        let parent = node.parent;
        let reports = |m: &Mod| matches!(m, Mod::OnPlaced(_) | Mod::OnSize(_) | Mod::OnText(_));
        let start_reporting = mods.iter().any(reports) && !node.mods.iter().any(reports);
        (node.rtl, node.policy, node.data, node.z) = (rtl, policy, data, z);
        match Rc::get_mut(&mut node.mods) {
            Some(old) if old.len() == mods.len() => {
                old.iter_mut().zip(mods).for_each(|(old, new)| *old = new);
            }
            _ => node.mods = mods.into_iter().collect(),
        }
        if start_reporting && !self.reporters.contains(&id) {
            self.reporters.push(id);
        }
        if relayout {
            self.mark_layout(id);
        }
        if relocate {
            self.mark_layout(self.layout_ancestor(parent));
        }
        self.forget_drawing(id);
        self.needs_draw = true;
    }

    pub fn add_watcher(&mut self) -> NodeId {
        let index = self.free_watchers.pop().unwrap_or_else(|| {
            self.watchers.push(Watcher { generation: 0, run: None });
            self.watchers.len() as u32 - 1
        });
        NodeId { index, generation: self.watchers[index as usize].generation }
    }

    pub fn watch(&mut self, id: NodeId, run: Rc<dyn Fn()>) {
        self.watchers[id.index as usize].run = Some(run);
        self.run_watcher(id);
    }

    pub fn run_watcher(&mut self, id: NodeId) {
        let watcher = &self.watchers[id.index as usize];
        if watcher.generation == id.generation
            && let Some(run) = watcher.run.clone()
        {
            observe(Some(Observer { root: self.id, node: id, phase: Phase::Watch }), || run());
        }
    }

    pub fn remove_watcher(&mut self, id: NodeId) {
        let watcher = &mut self.watchers[id.index as usize];
        watcher.generation += 1;
        watcher.run = None;
        self.free_watchers.push(id.index);
    }

    pub fn observer(&self, node: NodeId, phase: Phase) -> Observer {
        Observer { root: self.id, node, phase }
    }

    pub fn mark_layout(&mut self, id: NodeId) {
        let mut at = id;
        self.needs_draw = true;
        self.forget_drawing(id);
        while let Some(node) = self.get(at) {
            if self.laying_out == Some(at) {
                break;
            }
            let (parent, is_popup) = (node.parent, node.popup.is_some());
            if node.dirty && at != id && !node.is_group() && !node.left_out {
                break;
            }
            self.node_mut(at).dirty = true;
            if is_popup {
                break;
            }
            at = parent;
        }
    }

    pub fn forget_drawing(&mut self, mut id: NodeId) {
        if !self.has_recordings {
            return;
        }
        while let Some(Some(node)) = self.nodes.get_mut(id.index as usize)
            && node.generation == id.generation
        {
            node.recording = None;
            if node.popup.is_some() {
                break;
            }
            id = node.parent;
        }
    }

    pub fn flatten(&mut self, id: NodeId) {
        fn collect(core: &Core, id: NodeId, out: &mut SmallVec<[NodeId; 16]>) {
            for &child in &core.node(id).children {
                let node = core.node(child);
                if node.popup.is_some() {
                    continue;
                }
                if node.is_group() { collect(core, child, out) } else { out.push(child) }
            }
        }
        let mut flat = SmallVec::new();
        collect(self, id, &mut flat);
        if *self.node(id).flat != *flat {
            self.node_mut(id).flat = flat[..].into();
            self.mark_layout(id);
        }
    }

    pub fn stacked(&self, id: NodeId) -> Rc<[NodeId]> {
        let flat = self.node(id).flat.clone();
        if flat.iter().all(|&child| self.height(child) == 0.0) {
            return flat;
        }
        let mut sorted = flat.to_vec();
        sorted.sort_by(|&a, &b| self.height(a).total_cmp(&self.height(b)));
        sorted.into()
    }

    fn height(&self, id: NodeId) -> f32 {
        let node = self.node(id);
        let own = node.z.as_ref().map_or(0.0, Val::get);
        if node.scope.as_ref().is_none_or(|scope| scope.item.is_none()) {
            return own;
        }
        own + node.flat.iter().map(|&child| self.height(child)).sum::<f32>()
    }

    pub fn layout_ancestor(&self, mut id: NodeId) -> NodeId {
        while self.node(id).is_group() {
            id = self.node(id).parent;
        }
        id
    }

    pub fn layout_parent(&self, id: NodeId) -> NodeId {
        let node = self.node(id);
        if node.popup.is_some() || node.parent == NodeId::NONE {
            return NodeId::NONE;
        }
        self.layout_ancestor(node.parent)
    }

    pub fn round(&self, dp: f32) -> f32 {
        if dp.is_finite() { (dp * self.scale).round() / self.scale } else { dp }
    }

    pub fn ceil(&self, dp: f32) -> f32 {
        if dp.is_finite() { (dp * self.scale - 0.01).ceil() / self.scale } else { dp }
    }

    pub fn measure(&mut self, id: NodeId, constraints: Constraints) -> Size {
        let node = self.node_mut(id);
        node.left_out = false;
        if !node.dirty && node.constraints == Some(constraints) {
            return node.size;
        }
        node.dirty = false;
        node.recording = None;
        node.constraints = Some(constraints);
        let mods = node.mods.clone();
        node.levels.clear();
        node.levels.resize(mods.len() + 1, Level::default());
        let observer = self.observer(id, Phase::Layout);
        let size = observe(Some(observer), || self.measure_level(id, &mods, 0, constraints));
        self.node_mut(id).size = size;
        size
    }

    fn measure_level(&mut self, id: NodeId, mods: &Rc<[Mod]>, i: usize, c: Constraints) -> Size {
        let Some(m) = mods.get(i) else {
            let size = self.measure_content(id, c);
            self.node_mut(id).levels[i].size = size;
            return size;
        };
        let rtl = self.node(id).rtl;
        let mut offset = Point::ZERO;
        let size = match m {
            Mod::Padding(insets) => {
                let p = insets.get();
                let (left, right) = if rtl { (p.end, p.start) } else { (p.start, p.end) };
                let [left, right, top, bottom] =
                    [left, right, p.top, p.bottom].map(|v| self.round(v));
                offset = Point::new(left, top);
                let (w, h) = (left + right, top + bottom);
                let inner = self.measure_level(id, mods, i + 1, c.shrink(w, h));
                c.constrain(Size::new(inner.width + w, inner.height + h))
            }
            Mod::Size(bounds) => {
                let within = self.apply_bounds(bounds, c);
                let inner = self.measure_level(id, mods, i + 1, within);
                let size = c.constrain(within.constrain(inner));
                offset = Align::CENTER.offset(inner, size, false);
                size
            }
            Mod::SizeOf(size) => {
                let s = size.get();
                let fixed = |v: f32| v.is_finite().then(|| self.round(v.max(0.0)));
                let bounds = Bounds {
                    min_width: fixed(s.width),
                    max_width: fixed(s.width),
                    min_height: fixed(s.height),
                    max_height: fixed(s.height),
                    required: false,
                };
                let c = self.apply_bounds(&bounds, c);
                self.measure_level(id, mods, i + 1, c)
            }
            Mod::DefaultMinSize(width, height) => {
                let mut c = c;
                if c.min_width == 0.0 {
                    c.min_width = self.round(*width).min(c.max_width);
                }
                if c.min_height == 0.0 {
                    c.min_height = self.round(*height).min(c.max_height);
                }
                self.measure_level(id, mods, i + 1, c)
            }
            Mod::Fill { width, height } => {
                let mut c = c;
                if let Some(fraction) = width
                    && c.max_width.is_finite()
                {
                    let w = self.round(c.max_width * fraction).max(c.min_width);
                    (c.min_width, c.max_width) = (w, w);
                }
                if let Some(fraction) = height
                    && c.max_height.is_finite()
                {
                    let h = self.round(c.max_height * fraction).max(c.min_height);
                    (c.min_height, c.max_height) = (h, h);
                }
                self.measure_level(id, mods, i + 1, c)
            }
            Mod::Wrap { width, height, align, unbounded } => {
                let mut inner = c;
                if *width {
                    inner.min_width = 0.0;
                }
                if *height {
                    inner.min_height = 0.0;
                }
                if *unbounded {
                    (inner.max_width, inner.max_height) = (f32::INFINITY, f32::INFINITY);
                }
                let content = self.measure_level(id, mods, i + 1, inner);
                let size = c.constrain(content);
                let at = align.offset(content, size, rtl);
                offset = Point::new(self.round(at.x), self.round(at.y));
                size
            }
            Mod::AspectRatio(ratio) => {
                let by_width = Size::new(c.max_width, c.max_width / ratio);
                let by_height = Size::new(c.max_height * ratio, c.max_height);
                let fits =
                    |s: Size| s.width.is_finite() && s.height.is_finite() && c.constrain(s) == s;
                let c = if fits(by_width) {
                    Constraints::fixed(by_width)
                } else if fits(by_height) {
                    Constraints::fixed(by_height)
                } else if c.max_width.is_finite() {
                    Constraints::fixed(c.constrain(by_width))
                } else {
                    c
                };
                self.measure_level(id, mods, i + 1, c)
            }
            Mod::Intrinsic { axis, kind } => {
                let (min, max, cross_min, cross_max) = c.along(*axis);
                let extent = self.intrinsic_level(id, mods, i + 1, *axis, *kind, cross_max);
                let extent = self.ceil(extent).max(min).min(max);
                let c = Constraints::from_axis(*axis, (extent, extent), (cross_min, cross_max));
                self.measure_level(id, mods, i + 1, c)
            }
            Mod::TouchTarget(least) => {
                let inner = self.measure_level(id, mods, i + 1, c);
                let target = |v: f32, max: f32| v.max(self.round(*least).min(max));
                let size =
                    Size::new(target(inner.width, c.max_width), target(inner.height, c.max_height));
                offset = Align::CENTER.offset(inner, size, false);
                offset = Point::new(self.round(offset.x), self.round(offset.y));
                size
            }
            Mod::Scroll { state, axis, .. } => {
                let mut inner = c.loose();
                match axis {
                    Axis::Horizontal => {
                        (inner.min_height, inner.max_width) = (c.min_height, f32::INFINITY);
                    }
                    Axis::Vertical => {
                        (inner.min_width, inner.max_height) = (c.min_width, f32::INFINITY);
                    }
                }
                let content = self.measure_level(id, mods, i + 1, inner);
                let size = c.constrain(content);
                state.report(axis.main(size), axis.main(content));
                size
            }
            _ => self.measure_level(id, mods, i + 1, c),
        };
        self.node_mut(id).levels[i] = Level { size, offset };
        size
    }

    fn apply_bounds(&self, bounds: &Bounds, c: Constraints) -> Constraints {
        let resolve = |min: Option<f32>, max: Option<f32>, lo: f32, hi: f32| {
            let (min, max) = (min.map(|v| self.round(v)), max.map(|v| self.round(v)));
            if bounds.required {
                return (min.unwrap_or(lo), max.unwrap_or(hi));
            }
            let clamp = |v: f32| v.max(lo).min(hi);
            let max = max.map_or(hi, clamp);
            (min.map_or(lo, clamp).min(max.max(lo)), max)
        };
        let (min_width, max_width) =
            resolve(bounds.min_width, bounds.max_width, c.min_width, c.max_width);
        let (min_height, max_height) =
            resolve(bounds.min_height, bounds.max_height, c.min_height, c.max_height);
        Constraints { min_width, max_width, min_height, max_height }
    }

    fn measure_content(&mut self, id: NodeId, c: Constraints) -> Size {
        match self.node(id).policy.clone() {
            Policy::Group => unreachable!("groups are replaced by their children"),
            Policy::Empty => c.min(),
            Policy::Box(align, stretch) => {
                measure_box(&mut MeasureCx::new(self, id), align, stretch, c)
            }
            Policy::Linear { axis, arrange, cross } => {
                measure_linear(&mut MeasureCx::new(self, id), axis, arrange, cross, c)
            }
            Policy::Custom(measure) => {
                for &child in &*self.node(id).flat.clone() {
                    self.node_mut(child).left_out = true;
                }
                measure.measure(&mut MeasureCx::new(self, id), c)
            }
            Policy::Text => {
                let limits = [c.min_width, c.max_width, c.max_height];
                let layout = self.text_layout(id, limits, false);
                let text = self.node(id).text.as_ref().expect("text nodes carry text");
                let parts = text.spec.parts.clone();
                self.place_parts(id, &parts, layout.places(&parts));
                let size = layout.size();
                c.constrain(Size::new(self.ceil(size.width), self.ceil(size.height)))
            }
            Policy::Editor(input) => {
                let size = input.measure(&mut self.fonts, c);
                self.place_parts(id, &input.parts, input.places());
                let width = if input.is_label { self.ceil(size.width) } else { size.width };
                c.constrain(Size::new(width, self.ceil(size.height)))
            }
        }
    }

    fn place_parts(&mut self, id: NodeId, parts: &[TextPart], places: Vec<Vec<Rect>>) {
        if parts.is_empty() {
            return;
        }
        let children = self.node(id).flat.clone();
        for ((&child, part), lines) in children.iter().zip(parts).zip(places) {
            let Some(bounds) = lines.iter().copied().reduce(|a, b| a.union(&b)) else {
                self.node_mut(child).left_out = true;
                continue;
            };
            let [x0, y0, x1, y1] =
                [bounds.x0, bounds.y0, bounds.x1, bounds.y1].map(|v| self.round(v));
            let (at, size) = (Point::new(x0, y0), Size::new(x1 - x0, y1 - y0));
            if let TextPart::Over(_, lines_in_child) = part {
                lines_in_child.set(lines.iter().map(|line| line.translate(-at)).collect());
            }
            self.measure(child, Constraints::fixed(size));
            self.node_mut(child).position = at;
        }
    }

    fn text_layout(&mut self, id: NodeId, limits: [f32; 3], probe: bool) -> Rc<TextLayout> {
        let node = self.nodes[id.index as usize].as_mut().expect("node exists");
        let text = node.text.as_mut().expect("text nodes carry text");
        text.restyle();
        let [min, max, height] = limits;
        let result = match text.known(limits) {
            Some(known) => known.clone(),
            None => (limits, Rc::new(self.fonts.fit(&text.spec, min, max, height))),
        };
        let layout = result.1.clone();
        *(if probe { &mut text.probe } else { &mut text.layout }) = Some(result);
        layout
    }

    pub fn text_layout_id(&self, id: NodeId) -> Option<u64> {
        let node = self.node(id);
        match &node.policy {
            Policy::Editor(input) => Some(input.layout_id()),
            _ => Some(node.text.as_ref()?.layout.as_ref()?.1.id),
        }
    }

    pub fn laid_out_text(&self, id: NodeId) -> Option<Rc<TextLayout>> {
        let node = self.node(id);
        match &node.policy {
            Policy::Editor(input) => Some(Rc::new(input.text_layout())),
            _ => Some(node.text.as_ref()?.layout.as_ref()?.1.clone()),
        }
    }

    pub fn intrinsic(&mut self, id: NodeId, axis: Axis, kind: Intrinsic, cross: f32) -> f32 {
        let mods = self.node(id).mods.clone();
        let observer = self.observer(id, Phase::Layout);
        observe(Some(observer), || self.intrinsic_level(id, &mods, 0, axis, kind, cross))
    }

    fn intrinsic_level(
        &mut self,
        id: NodeId,
        mods: &Rc<[Mod]>,
        i: usize,
        axis: Axis,
        kind: Intrinsic,
        cross: f32,
    ) -> f32 {
        let Some(m) = mods.get(i) else {
            return self.intrinsic_content(id, axis, kind, cross);
        };
        let horizontal = axis == Axis::Horizontal;
        match m {
            Mod::Padding(insets) => {
                let p = insets.get();
                let width = self.round(p.start) + self.round(p.end);
                let height = self.round(p.top) + self.round(p.bottom);
                let (main, across) = if horizontal { (width, height) } else { (height, width) };
                let cross = (cross - across).max(0.0);
                self.intrinsic_level(id, mods, i + 1, axis, kind, cross) + main
            }
            Mod::Size(b) => {
                let (min, max, cross_max) = if horizontal {
                    (b.min_width, b.max_width, b.max_height)
                } else {
                    (b.min_height, b.max_height, b.max_width)
                };
                if let Some(fixed) = min.filter(|_| min == max) {
                    return self.round(fixed);
                }
                let cross = cross_max.map_or(cross, |v| v.min(cross));
                let extent = self.intrinsic_level(id, mods, i + 1, axis, kind, cross);
                extent.max(min.unwrap_or(0.0)).min(max.unwrap_or(f32::INFINITY))
            }
            Mod::SizeOf(size) => {
                let own = axis.main(size.get());
                if own.is_finite() {
                    return self.round(own);
                }
                self.intrinsic_level(id, mods, i + 1, axis, kind, cross)
            }
            Mod::DefaultMinSize(width, height) => {
                let min = if horizontal { *width } else { *height };
                self.intrinsic_level(id, mods, i + 1, axis, kind, cross).max(self.round(min))
            }
            Mod::AspectRatio(ratio) if cross.is_finite() => {
                if horizontal {
                    cross * ratio
                } else {
                    cross / ratio
                }
            }
            Mod::TouchTarget(least) => {
                self.intrinsic_level(id, mods, i + 1, axis, kind, cross).max(self.round(*least))
            }
            _ => self.intrinsic_level(id, mods, i + 1, axis, kind, cross),
        }
    }

    fn intrinsic_content(&mut self, id: NodeId, axis: Axis, kind: Intrinsic, cross: f32) -> f32 {
        match self.node(id).policy.clone() {
            Policy::Group | Policy::Empty => 0.0,
            Policy::Editor(input) if axis == Axis::Horizontal => {
                let (min, max) = input.content_widths(&mut self.fonts);
                self.ceil(if kind == Intrinsic::Min { min } else { max })
            }
            Policy::Editor(input) => {
                let height = input.intrinsic_height(&mut self.fonts, cross);
                self.ceil(height)
            }
            Policy::Box(..) => intrinsic_box(&mut MeasureCx::new(self, id), axis, kind, cross),
            Policy::Linear { axis: along, arrange, .. } => {
                let cx = &mut MeasureCx::new(self, id);
                intrinsic_linear(cx, along, arrange.gap(), axis, kind, cross)
            }
            Policy::Custom(measure) => {
                measure.intrinsic(&mut MeasureCx::new(self, id), axis, kind, cross)
            }
            Policy::Text if axis == Axis::Vertical => {
                let height = self.text_layout(id, [0.0, cross, f32::INFINITY], true).size().height;
                self.ceil(height)
            }
            Policy::Text => {
                let node = self.nodes[id.index as usize].as_mut().expect("node exists");
                let text = node.text.as_mut().expect("text nodes carry text");
                text.restyle();
                let spec = &text.spec;
                let (min, max) =
                    *text.widths.get_or_insert_with(|| self.fonts.content_widths(spec));
                self.ceil(if kind == Intrinsic::Min { min } else { max })
            }
        }
    }

    pub fn baseline(&self, id: NodeId, last: bool) -> Option<f32> {
        let node = self.node(id);
        let top: f32 = node.levels.iter().map(|l| l.offset.y).sum();
        if let Some(text) = &node.text {
            let layout = &text.layout.as_ref()?.1;
            let y = if last { layout.last_baseline() } else { layout.first_baseline() };
            return Some(top + y);
        }
        if let Policy::Editor(input) = &node.policy
            && input.is_label
        {
            return Some(top + input.baseline(last));
        }
        let mut lines = node
            .flat
            .iter()
            .filter_map(|&c| Some(self.baseline(c, last)? + self.node(c).position.y));
        let first = lines.next()?;
        Some(top + lines.fold(first, |a, b| if last { a.max(b) } else { a.min(b) }))
    }

    pub fn touch_margin(&self, id: NodeId) -> Option<Point> {
        let node = self.node(id);
        let mut at = Point::ZERO;
        for (m, level) in node.mods.iter().zip(&node.levels) {
            at += level.offset;
            if matches!(m, Mod::TouchTarget(_)) {
                return Some(at);
            }
        }
        let inside = |&c| Some(at + self.node(c).position + self.touch_margin(c)?);
        let closest = |a: Point, b: Point| Point::new(a.x.min(b.x), a.y.min(b.y));
        node.flat.iter().filter_map(inside).reduce(closest)
    }

    pub fn to_window(&self, id: NodeId, level: usize) -> Affine {
        let node = self.node(id);
        let parent = self.layout_parent(id);
        let mut m = if parent == NodeId::NONE {
            Affine::IDENTITY
        } else {
            self.to_window(parent, self.node(parent).mods.len())
        };
        m = m * Affine::translate(node.position.x, node.position.y);
        for i in 0..level.min(node.levels.len()) {
            m = m * self.step(node, i);
        }
        m
    }

    pub fn step(&self, node: &Node, i: usize) -> Affine {
        let Level { size, offset } = node.levels[i];
        let base = Affine::translate(offset.x, offset.y);
        match node.mods.get(i) {
            Some(Mod::Layer(layer)) => crate::state::untracked(|| layer.get()).matrix(size) * base,
            Some(Mod::Offset(by)) => {
                let by = crate::state::untracked(|| by.get());
                let x = if node.rtl { -by.x } else { by.x };
                Affine::translate(self.round(x), self.round(by.y)) * base
            }
            Some(Mod::Scroll { state, axis, reverse, .. }) => {
                let shift = state.shift(*axis, *reverse, node.rtl);
                let (x, y) = (self.round(shift.x), self.round(shift.y));
                Affine::translate(x, y) * base
            }
            _ => base,
        }
    }

    pub fn content_rect(&self, id: NodeId) -> Rect {
        let node = self.node(id);
        let size = node.level_size(node.mods.len());
        self.to_window(id, node.mods.len()).map_rect(&size.to_rect())
    }

    pub fn visible_rect(&self, id: NodeId) -> Rect {
        let mut rect = self.content_rect(id);
        let mut at = id;
        while at != NodeId::NONE {
            let node = self.node(at);
            for (i, m) in node.mods.iter().enumerate().take(node.levels.len()) {
                if matches!(m, Mod::Clip(_) | Mod::Scroll { .. }) {
                    let bounds = node.level_size(i).to_rect();
                    rect = rect.intersect(&self.to_window(at, i).map_rect(&bounds));
                }
            }
            at = self.layout_parent(at);
        }
        rect
    }

    pub fn window_rect(&self, id: NodeId) -> Rect {
        self.to_window(id, 0).map_rect(&self.node(id).size.to_rect())
    }
}
