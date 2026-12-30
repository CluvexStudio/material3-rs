use std::rc::Rc;

use material3_render::Rect;
use smallvec::SmallVec;

use crate::input::Interaction;
use crate::layout::Axis;
use crate::modifier::Mod;
use crate::scroll::Scroller;
use crate::text_input::TextInput;
use crate::tree::{Core, NodeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Checkbox,
    Switch,
    RadioButton,
    Tab,
    Image,
    Slider,
    ProgressIndicator,
    TextField,
    Dialog,
    Heading,
    ListItem,
    Menu,
    MenuItem,
    Tooltip,
    Navigation,
    RadioGroup,
    TabList,
    List,
    Link,
    ComboBox,
    Toolbar,
    ScrollBar,
    Status,
}

impl Role {
    fn is_container(self) -> bool {
        matches!(
            self,
            Self::Dialog
                | Self::Menu
                | Self::Navigation
                | Self::RadioGroup
                | Self::TabList
                | Self::List
                | Self::Toolbar
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Off,
    On,
    Mixed,
}

impl From<bool> for Toggle {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeInfo {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

#[derive(Clone)]
pub struct SetValue(pub Rc<dyn Fn(f32)>);

impl PartialEq for SetValue {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for SetValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SetValue")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Semantics {
    pub role: Option<Role>,
    pub label: Option<Rc<str>>,
    pub toggled: Option<Toggle>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    pub range: Option<RangeInfo>,
    pub value: Option<Rc<str>>,
    pub description: Option<Rc<str>>,
    pub error: Option<Rc<str>>,
    pub on_set: Option<SetValue>,
    pub disabled: bool,
    pub hidden: bool,
}

impl Semantics {
    pub fn role(role: Role) -> Self {
        Self { role: Some(role), ..Self::default() }
    }

    #[doc(alias = "contentDescription")]
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn toggled(mut self, toggled: impl Into<Toggle>) -> Self {
        self.toggled = Some(toggled.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn range(mut self, value: f32, min: f32, max: f32) -> Self {
        self.range = Some(RangeInfo { value, min, max, step: 0.0 });
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.range = self.range.map(|range| RangeInfo { step, ..range });
        self
    }

    pub fn value(mut self, value: impl Into<Rc<str>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn description(mut self, description: impl Into<Rc<str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<Rc<str>>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn on_set(mut self, f: impl Fn(f32) + 'static) -> Self {
        self.on_set = Some(SetValue(Rc::new(f)));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hidden() -> Self {
        Self { hidden: true, ..Self::default() }
    }

    fn merge(&mut self, inner: &Self) {
        self.role = self.role.or(inner.role);
        self.label = self.label.take().or_else(|| inner.label.clone());
        self.toggled = self.toggled.or(inner.toggled);
        self.selected = self.selected.or(inner.selected);
        self.expanded = self.expanded.or(inner.expanded);
        self.range = self.range.or(inner.range);
        self.value = self.value.take().or_else(|| inner.value.clone());
        self.description = self.description.take().or_else(|| inner.description.clone());
        self.error = self.error.take().or_else(|| inner.error.clone());
        self.on_set = self.on_set.take().or_else(|| inner.on_set.clone());
        self.disabled |= inner.disabled;
        self.hidden |= inner.hidden;
    }
}

#[derive(Clone)]
pub struct Element {
    pub id: u64,
    pub parent: Option<usize>,
    pub bounds: Rect,
    pub visible: Rect,
    pub in_view: bool,
    pub behind: bool,
    pub rtl: bool,
    pub semantics: Semantics,
    pub value: Option<Rc<str>>,
    pub texts: Vec<Rc<str>>,
    pub focused: bool,
    pub(crate) interaction: Option<Interaction>,
    pub(crate) click: Option<Rc<dyn Fn()>>,
    pub(crate) long_click: Option<(Rc<dyn Fn()>, Option<Rc<str>>)>,
    pub(crate) input: Option<Rc<TextInput>>,
    pub(crate) scrollers: SmallVec<[Rc<Scroller>; 1]>,
}

impl std::fmt::Debug for Element {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { semantics, bounds, value, focused, .. } = self;
        write!(f, "{semantics:?} at {bounds:?}, value: {value:?}, focused: {focused}")
    }
}

impl Element {
    pub fn label(&self) -> &str {
        self.semantics.label.as_deref().unwrap_or("")
    }

    pub fn can_click(&self) -> bool {
        self.click.is_some()
    }

    pub fn can_long_click(&self) -> bool {
        self.long_click.is_some()
    }

    pub fn long_click_label(&self) -> Option<&str> {
        self.long_click.as_ref()?.1.as_deref()
    }

    pub fn can_focus(&self) -> bool {
        self.interaction.is_some() && !self.semantics.disabled
    }

    pub fn is_editable(&self) -> bool {
        self.input.as_ref().is_some_and(|input| input.enabled && !input.read_only)
    }

    pub fn is_secret(&self) -> bool {
        self.input.as_ref().is_some_and(|input| input.mask.is_some())
    }

    pub fn is_multiline(&self) -> bool {
        self.input.as_ref().is_some_and(|input| !input.single_line)
    }

    pub fn can_scroll(&self) -> bool {
        !self.scrollers.is_empty()
    }

    pub fn scroll(&self, axis: Axis) -> Option<(f32, f32)> {
        let scroller = self.scroller(axis)?;
        let (offset, max) = scroller.target.position()?;
        Some((if scroller.reverse { max - offset } else { offset }, max))
    }

    pub(crate) fn scroller(&self, axis: Axis) -> Option<&Rc<Scroller>> {
        self.scrollers.iter().find(|scroller| scroller.axis == axis)
    }
}

impl Core {
    pub fn elements(&self) -> Vec<Element> {
        let mut out = Vec::new();
        let window = self.window.peek().to_rect();
        self.collect(self.root, None, window, &mut out);
        for (id, popup) in self.active_popups() {
            if popup.modal {
                out.iter_mut().for_each(|element| element.behind = true);
            }
            self.collect(id, None, window, &mut out);
        }
        out
    }

    fn collect(&self, id: NodeId, parent: Option<usize>, mut clip: Rect, out: &mut Vec<Element>) {
        let node = self.node(id);
        if !node.is_laid_out() || node.is_inert() {
            return;
        }
        let around = parent.and_then(|parent| out[parent].input.as_ref());
        if let Some(input) = around
            && node.mods.iter().any(|m| matches!(m, Mod::TextInput(i) if Rc::ptr_eq(i, input)))
        {
            return;
        }
        let mut semantics = Semantics::default();
        let (mut interesting, mut merges) = (false, false);
        let (mut interaction, mut click, mut long_click) = (None, None, None);
        let (mut editor, mut focus) = (None, None);
        let mut scrollers = SmallVec::new();
        let mut level = 0;
        for (i, m) in node.mods.iter().enumerate() {
            match m {
                Mod::Semantics(own) => {
                    let own = own.get();
                    semantics.merge(&own);
                    interesting = true;
                    merges |=
                        matches!(own.role, Some(Role::ListItem | Role::Tooltip | Role::Status))
                            || own.label.is_some() && !own.role.is_some_and(Role::is_container);
                    if interaction.is_none() {
                        level = i;
                    }
                }
                Mod::Click(c) => {
                    (interesting, merges) = (true, true);
                    semantics.disabled |= !c.enabled;
                    interaction = Some(c.interaction);
                    click = c.enabled.then(|| c.on_click.clone());
                    let held = c.on_long_click.clone().filter(|_| c.enabled);
                    long_click = held.map(|f| (f, c.long_click_label.clone()));
                    level = i;
                }
                Mod::Focus(own) => focus = Some(*own),
                Mod::Scroller(own) => {
                    if !own.enabled || own.target.position().is_none_or(|(_, max)| max <= 0.0) {
                        continue;
                    }
                    if !interesting {
                        level = i;
                    }
                    interesting = true;
                    scrollers.push(own.clone());
                }
                Mod::TextInput(input) if input.is_label => {
                    interesting = true;
                    semantics.label.get_or_insert_with(|| input.state.text().into());
                }
                Mod::TextInput(_) | Mod::TextField => {
                    let Some((_, input)) = self.text_input_in(id) else { continue };
                    interesting = true;
                    if matches!(m, Mod::TextField) {
                        (merges, level) = (true, i);
                    }
                    semantics.role.get_or_insert(Role::TextField);
                    semantics.disabled |= !input.enabled;
                    interaction = Some(input.interaction);
                    semantics.value = Some((*input.state.with(|text| input.show(text))).into());
                    editor = Some(input);
                }
                _ => {}
            }
        }
        if semantics.hidden {
            return;
        }
        if let Some(text) = &node.text {
            interesting = true;
            semantics.label.get_or_insert_with(|| text.spec.text.clone());
        }
        let mut parent = parent;
        let window = clip;
        for (i, m) in node.mods.iter().enumerate() {
            if matches!(m, Mod::Scroller(_) | Mod::Clip(_)) {
                let bounds = self.to_window(id, i).map_rect(&node.level_size(i).to_rect());
                clip = clip.intersect(&bounds);
            }
        }
        if interesting {
            let mut texts = Vec::new();
            if merges && (semantics.label.is_none() || editor.is_some()) {
                self.texts(id, &mut texts);
                let words: Rc<str> = texts.join(" ").into();
                if semantics.label.is_none() {
                    semantics.label = Some(words);
                } else if !words.is_empty() {
                    semantics.description.get_or_insert(words);
                }
            }
            let interaction = interaction.or(focus);
            let bounds = self.to_window(id, level).map_rect(&node.level_size(level).to_rect());
            let in_view = !window.is_empty() && bounds.intersects(&window);
            out.push(Element {
                id: id.to_u64(),
                parent,
                bounds,
                visible: if in_view { bounds.intersect(&window) } else { bounds },
                in_view,
                behind: false,
                rtl: node.rtl,
                value: semantics.value.clone(),
                texts,
                focused: interaction.is_some_and(super::input::Interaction::is_focused),
                semantics,
                interaction,
                click,
                long_click,
                input: editor,
                scrollers,
            });
            parent = Some(out.len() - 1);
        }
        for &child in node.flat.iter() {
            if merges {
                self.collect_controls(child, parent, clip, out);
            } else {
                self.collect(child, parent, clip, out);
            }
        }
    }

    fn collect_controls(
        &self,
        id: NodeId,
        parent: Option<usize>,
        clip: Rect,
        out: &mut Vec<Element>,
    ) {
        let node = self.node(id);
        if node.mods.iter().any(|m| is_control(m) || matches!(m, Mod::TextInput(_))) {
            return self.collect(id, parent, clip, out);
        }
        let hidden = |m: &Mod| matches!(m, Mod::Semantics(s) if s.get().hidden);
        if !node.is_inert() && !node.mods.iter().any(hidden) {
            node.flat.iter().for_each(|&child| self.collect_controls(child, parent, clip, out));
        }
    }

    fn texts(&self, id: NodeId, out: &mut Vec<Rc<str>>) {
        for &child in self.node(id).flat.iter() {
            let node = self.node(child);
            let skip = |m: &Mod| is_control(m) || matches!(m, Mod::Semantics(s) if s.get().hidden);
            if node.is_inert() || node.mods.iter().any(skip) {
                continue;
            }
            let label = node.mods.iter().find_map(|m| match m {
                Mod::Semantics(s) => s.get().label,
                Mod::TextInput(input) if input.is_label => Some(input.state.text().into()),
                _ => None,
            });
            match (label, &node.text) {
                (Some(label), _) => out.push(label),
                (None, Some(text)) => out.push(text.spec.text.clone()),
                _ => self.texts(child, out),
            }
        }
    }
}

fn is_control(m: &Mod) -> bool {
    match m {
        Mod::Click(_) | Mod::Focus(_) => true,
        Mod::Semantics(s) => s.get().role == Some(Role::Slider),
        _ => false,
    }
}
