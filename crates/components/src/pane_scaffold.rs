use std::cell::Cell;
use std::ops::RangeBounds;
use std::rc::Rc;

use material3_locale::Label;
use material3_ui::{
    Anim, BackGesture, Color, Constraints, Corners, Easing, Hinge, Insets, Interaction, Layer,
    MeasureCx, Modifier, Motion, Point, Rect, Shape, Size, State, Ui, Val, untracked,
};

use crate::drag_handle::DragHandleStyles;
use crate::pane_places::{
    Arrangement, Change, Cuts, Extent, LATE_SPRING, Rects, SPRING, Step, steps,
};
use crate::pane_resize::{Edge, Limits, Resizer};
use crate::pane_split::{Border, PaneSplit, SplitAt};
use crate::panes::{Float, Pane, PaneLayout, PaneNavigator, PaneValue, Route, Values};
use crate::scrim::Scrim;
use crate::setters::{Slot, setters};
use crate::surface::Surface;
use crate::theme::Material;

const SCRIM: u32 = 3;
const HANDLE: u32 = 4;

const FLOATING_ELEVATION: f32 = 15.0;
const FLOATING_CORNERS: f32 = 28.0;

const DURATION: f64 = 0.46;
const PREVIEW: [f32; 3] = [0.1, 0.15, 0.2];
const PREVIEW_EASING: Easing = Easing::Cubic([0.1, 0.1, 0.0, 1.0]);

/// A layout with up to three panes, which shows as many beside each other as the window has space
/// for.
///
/// [`Panes`](crate::Panes) decides how the panes adapt, and a [`PaneNavigator`] which of them are
/// visible. The back gesture goes back in its history.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let panes = Panes::list_detail().navigator(ui);
/// PaneScaffold::new(panes)
///     .list(|ui| {
///         for name in ["Lake", "Forest", "Desert"] {
///             ui.key(name, |ui| {
///                 ListItem::new(name).on_click(move || panes.go_to(Pane::DETAIL, name)).show(ui);
///             });
///         }
///     })
///     .detail(|ui| ui.text(panes.content(Pane::DETAIL).unwrap_or("Choose a place")))
///     .width(Pane::LIST, 320.0)
///     .resizable()
///     .show(ui);
/// # }
/// ```
#[doc(alias = "ListDetailPaneScaffold")]
#[doc(alias = "NavigableListDetailPaneScaffold")]
#[doc(alias = "SupportingPaneScaffold")]
#[doc(alias = "NavigableSupportingPaneScaffold")]
#[doc(alias = "ThreePaneScaffold")]
#[must_use = "call `show` to add the panes"]
pub struct PaneScaffold<'a> {
    route: Rc<dyn Route>,
    parts: [Part<'a>; 3],
    stops: Option<Rc<[SplitAt]>>,
    split: Option<PaneSplit>,
    handle: Option<DragHandleStyles>,
    modifier: Modifier,
}

#[derive(Default)]
struct Part<'a> {
    content: Option<Slot<'a>>,
    width: Option<Extent>,
    height: Option<Extent>,
    limits: Option<Limits>,
    look: FloatingLook,
}

#[derive(Clone, Default)]
struct FloatingLook {
    shape: Option<Shape>,
    color: Option<Val<Color>>,
    handle: Option<DragHandleStyles>,
}

impl<'a> PaneScaffold<'a> {
    /// Creates a scaffold whose visible panes follow from `panes`.
    pub fn new<K: Clone + PartialEq + 'static>(panes: PaneNavigator<K>) -> Self {
        Self {
            route: Rc::new(panes),
            parts: Default::default(),
            stops: None,
            split: None,
            handle: None,
            modifier: Modifier::new(),
        }
    }

    /// Sets the content of a pane. A pane without content takes no space.
    pub fn pane(mut self, pane: Pane, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.parts[pane as usize].content = Some(Box::new(content));
        self
    }

    /// Sets the content of [`Pane::LIST`].
    pub fn list(self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.pane(Pane::LIST, content)
    }

    /// Sets the content of [`Pane::DETAIL`].
    pub fn detail(self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.pane(Pane::DETAIL, content)
    }

    /// Sets the content of [`Pane::EXTRA`].
    pub fn extra(self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.pane(Pane::EXTRA, content)
    }

    /// Sets the content of [`Pane::MAIN`].
    pub fn main(self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.pane(Pane::MAIN, content)
    }

    /// Sets the content of [`Pane::SUPPORTING`].
    pub fn supporting(self, content: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        self.pane(Pane::SUPPORTING, content)
    }

    /// Sets the width of a pane. The default is [`PaneLayout::pane_width`].
    ///
    /// Of the panes beside each other, the most important one takes the remaining width. If there
    /// is too little space, all become narrower in the same proportion.
    #[doc(alias = "preferredWidth")]
    pub fn width(mut self, pane: Pane, width: impl Into<Extent>) -> Self {
        self.parts[pane as usize].width = Some(width.into());
        self
    }

    /// Sets the height of a pane that floats or is below another one. The default is
    /// [`PaneLayout::pane_height`].
    ///
    /// Below another pane it is at most half of the height of the scaffold.
    #[doc(alias = "preferredHeight")]
    pub fn height(mut self, pane: Pane, height: impl Into<Extent>) -> Self {
        self.parts[pane as usize].height = Some(height.into());
        self
    }

    /// Sets the shape of a pane while it floats. By default its free corners are round.
    pub fn shape(mut self, pane: Pane, shape: impl Into<Shape>) -> Self {
        self.parts[pane as usize].look.shape = Some(shape.into());
        self
    }

    /// Sets the color of the container of a pane while it floats. By default it follows from the
    /// theme.
    pub fn color(mut self, pane: Pane, color: impl Into<Val<Color>>) -> Self {
        self.parts[pane as usize].look.color = Some(color.into());
        self
    }

    /// Adds a handle to a pane while it floats at an edge, to change its size.
    ///
    /// `limits` are the smallest and the largest size in dp, for example `200.0..=600.0`. A side
    /// without a limit goes as far as the space allows.
    #[doc(alias = "dragToResizeHandle")]
    #[doc(alias = "rememberDragToResizeState")]
    pub fn resizable_pane(mut self, pane: Pane, limits: impl RangeBounds<f32>) -> Self {
        self.parts[pane as usize].limits = Some(Limits::new(limits));
        self
    }

    /// Adds a handle between two panes beside each other, to move the border freely.
    #[doc(alias = "paneExpansionDragHandle")]
    pub fn resizable(self) -> Self {
        self.resizable_to([])
    }

    /// Adds a handle between two panes beside each other that moves the border to one of `places`.
    ///
    /// Without places the border moves freely.
    pub fn resizable_to(mut self, places: impl IntoIterator<Item = SplitAt>) -> Self {
        self.stops = Some(places.into_iter().collect());
        self
    }

    /// Sets the state of the borders, to read and change their places from outside.
    #[doc(alias = "paneExpansionState")]
    pub fn split(mut self, split: PaneSplit) -> Self {
        self.split = Some(split);
        self
    }

    /// Sets the looks of the handles. By default they follow from the theme.
    pub fn handle_styles(mut self, styles: DragHandleStyles) -> Self {
        self.handle = Some(styles);
        self
    }

    setters!(modifier);

    /// Adds the panes to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let Self { route, mut parts, .. } = self;
        let (plan, values, previous) = (route.plan(), route.values(), route.previous());
        let stage = Stage::new(ui);

        let has_gone = ui.remember(|| false);
        let back = route.clone();
        let gesture = ui.on_back(previous.is_some(), move || {
            has_gone.set(true);
            back.back();
        });
        ui.on_change(
            move || gesture.is_active(),
            move |is_active| {
                if is_active {
                    has_gone.set(false);
                }
            },
        );
        let previews =
            ui.derive(move || gesture.progress() > 0.0 && (gesture.is_active() || !has_gone.get()));
        let preview = previous.filter(|_| previews.get());

        stage.departures.get();
        stage.prepare(values, plan.layout);
        move_focus(ui, &stage, route.current());

        let insets = ui.safe_area();
        let wishes = parts.each_ref().map(|part| {
            let PaneLayout { pane_width, pane_height, .. } = plan.layout;
            let or = |wish: Option<Extent>, default| wish.unwrap_or(Extent::Dp(default));
            part.content.as_ref()?;
            Some([or(part.width, pane_width), or(part.height, pane_height)])
        });
        let resizers = Pane::ALL.map(|pane| {
            let limits = parts[pane as usize].limits?;
            Some(ui.key(pane, |ui| Resizer::new(ui, limits)))
        });
        let arrangement = Arrangement {
            order: plan.order,
            layout: plan.layout,
            wishes,
            insets,
            resizers,
            cuts: Cuts::default(),
        };
        let side_by_side: Vec<Pane> = (plan.order.into_iter())
            .filter(|pane| wishes[*pane as usize].is_some())
            .filter(|pane| values[*pane as usize] == PaneValue::Expanded)
            .collect();
        let split = self.split.unwrap_or_else(|| PaneSplit::new(ui));
        let mut border = match (side_by_side[..].try_into(), self.stops) {
            (Ok(panes), Some(stops)) => {
                Some(Border { split, panes, stops, measured: stage.measured })
            }
            _ => None,
        };

        let is_seen = |pane: Pane| {
            let visible = |values: &Values| values[pane as usize] != PaneValue::Hidden;
            [Some(&values), preview.as_ref()].into_iter().flatten().find(|v| visible(v)).copied()
        };
        let (mut is_kept, mut floats) = ([false; 3], [None; 3]);
        for pane in Pane::ALL {
            let (i, actor) = (pane as usize, &stage.actors[pane as usize]);
            let seen = is_seen(pane);
            if let Some(values) = seen {
                actor.look.set(Look::new(pane, &values, &arrangement));
            }
            let is_present = seen.is_some() || actor.leaves();
            let waits = actor.is_built.get() && (actor.waits.get() || route.has_been_to(pane));
            is_kept[i] = parts[i].content.is_some() && (is_present || waits);
            actor.is_built.set(is_kept[i]);
            if let PaneValue::Floating(float) = actor.look.get().value
                && is_kept[i]
                && is_present
            {
                floats[i] = Some(float);
            }
        }
        let is_modal = |pane: &Pane| {
            let is_visible = values[*pane as usize] != PaneValue::Hidden;
            is_visible && floats[*pane as usize].is_some_and(|float: Float| float.modal)
        };
        let is_blocked = Pane::ALL.iter().any(is_modal);

        let (hinges, place) = (ui.hinges().get(), ui.remember(|| Rect::ZERO));
        let mut modifier = self.modifier.fill();
        if !hinges.is_empty() {
            modifier = modifier.on_placed(move |rect| place.set(rect));
        }
        let scale = stage.scale;
        let modifier = modifier.layer(Val::new(move || Layer::scale(scale.get())));
        let scene =
            Scene { stage: stage.clone(), arrangement, preview, gesture, split, hinges, place };
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| scene.measure(cx, c);
        ui.layout(modifier, measure, |ui| {
            for pane in plan.order {
                let part = &mut parts[pane as usize];
                let Some(content) = part.content.take().filter(|_| is_kept[pane as usize]) else {
                    continue;
                };
                let look = FloatingLook { handle: self.handle, ..part.look.clone() };
                let floating = floats[pane as usize];
                let is_visible = values[pane as usize] != PaneValue::Hidden;
                let is_inert = !is_visible || is_blocked && !is_modal(&pane);
                ui.key(pane, |ui| {
                    let actor = &stage.actors[pane as usize];
                    let resizer = resizers[pane as usize];
                    actor.show(ui, pane, floating.map(|f| (f, look)), resizer, is_inert, content);
                });
                if border.as_ref().is_some_and(|border| border.panes[0] == pane)
                    && let Some(border) = border.take()
                {
                    let modifier = Modifier::new().layout_id(HANDLE).z_index(0.5).inert(is_blocked);
                    border.show(ui, modifier, self.handle);
                }
            }
            let modal = floats.iter().position(|float| float.is_some_and(|float| float.modal));
            if let Some(modal) = modal {
                let alpha = stage.actors[modal].alpha;
                let modifier = Modifier::new().layout_id(SCRIM).z_index(1.0).inert(!is_blocked);
                Scrim::new(Val::new(move || alpha.get()))
                    .modifier(modifier)
                    .on_click(ui.label(Label::CloseSheet), move || route.back())
                    .show(ui);
            }
        });
    }
}

fn move_focus(ui: &mut Ui<'_>, stage: &Rc<Stage>, current: Pane) {
    let last = stage.current.replace(Some(current)).filter(|last| *last != current);
    let focused = ui.focused().filter(|focus| untracked(|| focus.is_focus_visible()));
    let (Some(last), Some(focused)) = (last, focused) else { return };
    stage.actors[last as usize].focus.set(Some(focused));
    let actor = &stage.actors[current as usize];
    let before = actor.focus.take().filter(|_| actor.is_built.get());
    let target = before.unwrap_or(actor.entry);
    ui.effect((last, current), move || target.request_focus());
}

#[derive(Clone, Copy)]
struct Look {
    value: PaneValue,
    insets: Insets,
}

impl Look {
    fn new(pane: Pane, values: &Values, arrangement: &Arrangement) -> Self {
        let Arrangement { order, wishes, insets, .. } = arrangement;
        let value = values[pane as usize];
        let column = if let PaneValue::Below(above) = value { above } else { pane };
        let is_side_by_side = |pane: &&Pane| {
            wishes[**pane as usize].is_some() && values[**pane as usize] == PaneValue::Expanded
        };
        let insets = match value {
            PaneValue::Floating(Float { align, .. }) => Insets {
                start: if align.x <= -1.0 { insets.start } else { 0.0 },
                end: if align.x >= 1.0 { insets.end } else { 0.0 },
                top: if align.y <= -1.0 { insets.top } else { 0.0 },
                bottom: if align.y >= 1.0 { insets.bottom } else { 0.0 },
            },
            _ => {
                let is_first = order.iter().find(is_side_by_side) == Some(&column);
                let is_last = order.iter().rev().find(is_side_by_side) == Some(&column);
                let is_above = values.contains(&PaneValue::Below(pane));
                Insets {
                    start: if is_first { insets.start } else { 0.0 },
                    end: if is_last { insets.end } else { 0.0 },
                    top: if column == pane { insets.top } else { 0.0 },
                    bottom: if is_above { 0.0 } else { insets.bottom },
                }
            }
        };
        Self { value, insets }
    }
}

struct Actor {
    bounds: Anim<Rect>,
    slide: Anim<Point>,
    alpha: Anim<f32>,
    place: Cell<Rect>,
    is_laid_out: Cell<bool>,
    leaves: Rc<Cell<bool>>,
    waits: Cell<bool>,
    look: Cell<Look>,
    is_built: Cell<bool>,
    entry: Interaction,
    focus: Cell<Option<Interaction>>,
}

impl Actor {
    fn new(ui: &mut Ui<'_>) -> Self {
        Self {
            bounds: ui.anim(Rect::ZERO),
            slide: ui.anim(Point::ZERO),
            alpha: ui.anim(1.0),
            place: Cell::new(Rect::ZERO),
            is_laid_out: Cell::default(),
            leaves: Rc::default(),
            waits: Cell::default(),
            look: Cell::new(Look { value: PaneValue::Hidden, insets: Insets::ZERO }),
            is_built: Cell::default(),
            entry: ui.interaction(),
            focus: Cell::default(),
        }
    }

    fn leaves(&self) -> bool {
        self.leaves.get()
    }

    fn rest(&self) {
        self.bounds.snap_to(Rect::ZERO);
        self.slide.snap_to(Point::ZERO);
        self.alpha.snap_to(1.0);
        self.leaves.set(false);
    }

    fn show(
        &self,
        ui: &mut Ui<'_>,
        pane: Pane,
        floating: Option<(Float, FloatingLook)>,
        resizer: Option<Resizer>,
        is_inert: bool,
        content: Slot<'_>,
    ) {
        let (slide, alpha) = (self.slide, self.alpha);
        let mut modifier = Modifier::new()
            .layout_id(pane as u32)
            .z_index(if floating.is_some() { 2.0 } else { 0.0 })
            .inert(is_inert)
            .focus_entry(self.entry)
            .alpha(Val::new(move || alpha.get().clamp(0.0, 1.0)));
        let (mut color, mut edge, mut handle) = (ui.content_color(), None, None);
        if let Some((float, look)) = floating {
            (edge, handle) = (Edge::of(float), look.handle);
            let mut surface = Surface::new()
                .modifier(modifier)
                .shape(look.shape.unwrap_or_else(|| floating_shape(float).into()))
                .elevation(FLOATING_ELEVATION);
            if let Some(color) = look.color {
                surface = surface.color(color);
            }
            (modifier, color) = surface.decorate(ui);
        }
        let modifier = modifier.clip(Shape::RECT).offset(Val::new(move || slide.get()));
        let content = |ui: &mut Ui<'_>| ui.with_color(color, content);
        ui.with_safe_area(self.look.get().insets, |ui| match resizer {
            Some(resizer) => resizer.show(ui, modifier, edge, handle, content),
            None => ui.stack(modifier, content),
        });
    }
}

fn floating_shape(float: Float) -> Corners {
    let [start, end] = [float.align.x <= -1.0, float.align.x >= 1.0];
    let [top, bottom] = [float.align.y <= -1.0, float.align.y >= 1.0];
    let corner = |is_docked: bool| if is_docked { 0.0 } else { FLOATING_CORNERS };
    Corners::new([
        corner(top || start),
        corner(top || end),
        corner(bottom || end),
        corner(bottom || start),
    ])
}

#[derive(Clone, Copy)]
struct Turn {
    from: Values,
    animates: bool,
}

struct Stage {
    actors: [Actor; 3],
    scale: Anim<f32>,
    values: Cell<Values>,
    layout: Cell<Option<PaneLayout>>,
    turn: Cell<Option<Turn>>,
    previewed: Cell<bool>,
    departures: State<u32>,
    measured: State<(f32, f32)>,
    current: Cell<Option<Pane>>,
}

impl Stage {
    #[track_caller]
    fn new(ui: &mut Ui<'_>) -> Rc<Self> {
        ui.component(|ui| {
            let actors = [(); 3].map(|_| Actor::new(ui));
            let scale = ui.anim(1.0);
            let (departures, measured) = (ui.remember(|| 0), ui.remember(|| (0.0, 0.0)));
            ui.memo((), move |_| Self {
                actors,
                scale,
                values: Cell::new([PaneValue::Hidden; 3]),
                layout: Cell::default(),
                turn: Cell::default(),
                previewed: Cell::default(),
                departures,
                measured,
                current: Cell::default(),
            })
        })
    }

    fn prepare(&self, values: Values, layout: PaneLayout) {
        let old = self.values.replace(values);
        let old_layout = self.layout.replace(Some(layout));
        if old == values && old_layout == Some(layout) {
            return;
        }
        let animates = old_layout == Some(layout);
        for (actor, (was, is)) in self.actors.iter().zip(old.into_iter().zip(values)) {
            let was_visible = was != PaneValue::Hidden || actor.leaves() || actor.waits.get();
            let is_leaving = was_visible && is == PaneValue::Hidden;
            actor.leaves.set(is_leaving && animates && !actor.waits.get());
            actor.waits.set(is_leaving && !animates);
        }
        let turn = match self.turn.get() {
            Some(last) => Turn { animates: animates && last.animates, ..last },
            None => Turn { from: old, animates },
        };
        self.turn.set(Some(turn));
    }

    fn start(&self, turn: Turn, arrangement: &Arrangement, rects: &Rects, size: Size) {
        let values = self.values.get();
        let steps = steps(arrangement.order, &turn.from, &values);
        let before = self.actors.each_ref().map(|actor| {
            actor.is_laid_out.get().then(|| add(actor.place.get(), actor.bounds.peek()))
        });
        let change = Change {
            order: arrangement.order,
            steps,
            size,
            values: [&turn.from, &values],
            rects: [&before, rects],
        };
        for pane in Pane::ALL {
            let (i, actor) = (pane as usize, &self.actors[pane as usize]);
            let (now, slide) = (before[i], actor.slide.peek());
            if !turn.animates {
                actor.rest();
                continue;
            }
            match (steps[i], now, rects[i]) {
                (Step::Stay, Some(now), Some(place)) => {
                    let speed = add(actor.bounds.velocity(), at(actor.slide.velocity()));
                    actor.bounds.snap_to(difference(add(now, at(slide)), place));
                    actor.bounds.fling_to(Rect::ZERO, speed, SPRING);
                    actor.slide.snap_to(Point::ZERO);
                    actor.alpha.animate_to(1.0, SPRING);
                }
                (step @ (Step::Enter(_) | Step::EnterLate(_)), now, Some(place)) => {
                    let (from, speed) = match now {
                        Some(now) => {
                            (now.origin() + slide - place.origin(), actor.slide.velocity())
                        }
                        None => (change.shift(pane), Point::ZERO),
                    };
                    let is_late = matches!(step, Step::EnterLate(_)) && now.is_none();
                    let motion = if is_late { LATE_SPRING } else { SPRING };
                    actor.bounds.snap_to(Rect::ZERO);
                    actor.alpha.snap_to(1.0);
                    actor.slide.snap_to(from);
                    actor.slide.fling_to(Point::ZERO, speed, motion);
                }
                (Step::FadeIn, now, Some(_)) => {
                    actor.bounds.snap_to(Rect::ZERO);
                    actor.slide.snap_to(Point::ZERO);
                    if now.is_none() {
                        actor.alpha.snap_to(0.0);
                    }
                    actor.alpha.animate_to(1.0, SPRING);
                }
                (Step::Exit(_), Some(now), _) => {
                    actor.place.set(now);
                    actor.bounds.snap_to(Rect::ZERO);
                    let to = change.shift(pane);
                    actor.slide.animate_to_then(to, SPRING, self.departure(actor));
                }
                (Step::FadeOut, Some(now), _) => {
                    actor.place.set(now);
                    actor.bounds.snap_to(Rect::ZERO);
                    actor.alpha.animate_to_then(0.0, SPRING, self.departure(actor));
                }
                (Step::None, Some(_), _) if actor.leaves() => {}
                _ => actor.rest(),
            }
        }
        self.scale.animate_to(1.0, Motion::DEFAULT);
    }

    fn departure(&self, actor: &Actor) -> impl FnOnce() + 'static {
        let (leaves, departures) = (actor.leaves.clone(), self.departures);
        move || {
            leaves.set(false);
            departures.update(|count| *count += 1);
        }
    }
}

struct Scene {
    stage: Rc<Stage>,
    arrangement: Arrangement,
    preview: Option<Values>,
    gesture: BackGesture,
    split: PaneSplit,
    hinges: Rc<[Hinge]>,
    place: State<Rect>,
}

impl Scene {
    fn arrangement(&self, rtl: bool) -> Arrangement {
        let mut arrangement = self.arrangement.clone();
        if !self.hinges.is_empty() {
            let (policy, place) = (arrangement.layout.hinges, self.place.get());
            arrangement.cuts = Cuts::new(&self.hinges, policy, place, rtl);
        }
        arrangement
    }

    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (stage, arrangement) = (&self.stage, &self.arrangement(cx.is_rtl()));
        let size = c.max();
        if cx.is_intrinsic() {
            return size;
        }
        let values = stage.values.get();
        let places = arrangement.places(&values, size, self.split_in(&values, size));
        let mut rects = places.rects;
        if let Some(turn) = stage.turn.take() {
            stage.start(turn, arrangement, &rects, size);
        } else if stage.previewed.get() && self.preview.is_none() {
            stage.actors.iter().for_each(Actor::rest);
            stage.scale.snap_to(1.0);
        }
        stage.previewed.set(self.preview.is_some());
        if let Some(preview) = &self.preview {
            self.follow_finger(arrangement, &values, preview, &mut rects, size);
        }
        let margin = arrangement.layout.column_gap / 2.0;
        let middle = places.middle.map(|middle| middle.min(size.width - margin).max(margin));
        if let Some(middle) = middle {
            stage.measured.set((middle, size.width));
        }

        for pane in Pane::ALL {
            let actor = &stage.actors[pane as usize];
            let leaving = actor.leaves().then(|| actor.place.get());
            let place = rects[pane as usize].or(leaving);
            let child = cx.find(pane as u32).zip(place);
            actor.is_laid_out.set(child.is_some());
            if let Some((child, place)) = child {
                actor.place.set(place);
                let now = add(place, actor.bounds.get());
                let [x0, y0, x1, y1] = [now.x0, now.y0, now.x1, now.y1].map(|v| cx.round(v));
                let own = Size::new((x1 - x0).max(0.0), (y1 - y0).max(0.0));
                cx.measure(child, Constraints::fixed(own));
                cx.place_start(child, x0, y0, size.width);
            }
        }
        if let Some(scrim) = cx.find(SCRIM) {
            cx.measure(scrim, Constraints::fixed(size));
            cx.place(scrim, 0.0, 0.0);
        }
        if let (Some(handle), Some(middle)) = (cx.find(HANDLE), middle) {
            let own = cx.measure(handle, Constraints::up_to(size));
            let (x, y) = (middle - own.width / 2.0, (size.height - own.height) / 2.0);
            cx.place_start(handle, x, y, size.width);
        }
        size
    }

    fn split_in(&self, values: &Values, size: Size) -> Option<(f32, bool)> {
        let is_missing = |pane: &Pane| {
            self.arrangement.wishes[*pane as usize].is_none()
                || values[*pane as usize] != PaneValue::Expanded
        };
        let mut missing = Pane::ALL.into_iter().filter(is_missing);
        match (missing.next(), missing.next()) {
            (Some(pane), None) => self.split.place(pane, size.width),
            _ => None,
        }
    }

    fn follow_finger(
        &self,
        arrangement: &Arrangement,
        values: &Values,
        preview: &Values,
        rects: &mut Rects,
        size: Size,
    ) {
        let Self { stage, gesture, .. } = self;
        let there = arrangement.places(preview, size, self.split_in(preview, size)).rects;
        let is_expanded = |value: &&PaneValue| **value == PaneValue::Expanded;
        let columns = values.iter().filter(is_expanded).count().clamp(1, 3);
        let fraction = PREVIEW_EASING.apply(gesture.progress()) * PREVIEW[columns - 1];
        let part =
            |motion: Motion| motion.sample(fraction as f64 * DURATION, 0.0, 1.0, 0.0, 0.0).value;

        let steps = steps(arrangement.order, values, preview);
        let change = Change {
            order: arrangement.order,
            steps,
            size,
            values: [values, preview],
            rects: [&rects.clone(), &there],
        };
        let shifts = Pane::ALL.map(|pane| change.shift(pane));
        for pane in Pane::ALL {
            let (i, actor) = (pane as usize, &stage.actors[pane as usize]);
            match (steps[i], rects[i], there[i]) {
                (Step::Stay, Some(from), Some(to)) => {
                    let way = difference(to, from);
                    let part = part(SPRING);
                    let bounds = [way.x0, way.y0, way.x1, way.y1].map(|v| v * part);
                    actor.bounds.snap_to(Rect::new(bounds[0], bounds[1], bounds[2], bounds[3]));
                }
                (Step::Enter(_), _, Some(to)) => {
                    rects[i] = Some(to);
                    actor.slide.snap_to(shifts[i] * (1.0 - part(SPRING)));
                }
                (Step::EnterLate(_), _, Some(to)) => {
                    rects[i] = Some(to);
                    actor.slide.snap_to(shifts[i] * (1.0 - part(LATE_SPRING)));
                }
                (Step::FadeIn, _, Some(to)) => {
                    rects[i] = Some(to);
                    actor.alpha.snap_to(part(SPRING));
                }
                (Step::Exit(_), ..) => actor.slide.snap_to(shifts[i] * part(SPRING)),
                (Step::FadeOut, ..) => actor.alpha.snap_to(1.0 - part(SPRING)),
                _ => {}
            }
        }
        stage.scale.snap_to(0.00125 / (fraction + 0.025) + 0.95);
    }
}

fn add(a: Rect, b: Rect) -> Rect {
    Rect::new(a.x0 + b.x0, a.y0 + b.y0, a.x1 + b.x1, a.y1 + b.y1)
}

fn difference(a: Rect, b: Rect) -> Rect {
    Rect::new(a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1)
}

fn at(p: Point) -> Rect {
    Rect::new(p.x, p.y, p.x, p.y)
}
