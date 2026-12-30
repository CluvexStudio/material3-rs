use std::time::{Duration, Instant};

#[cfg(not(target_os = "android"))]
use accesskit::DeactivationHandler;
use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, CustomAction, Invalid,
    Live, Node, NodeId, Rect, Role, ScrollUnit, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use material3_ui::{Axis, Element, Root, Toggle};
use winit::event_loop::EventLoopProxy;

use crate::window::Message;

const WINDOW: NodeId = NodeId(u64::MAX);

const PAUSE: Duration = Duration::from_millis(100);

const PAGE: f32 = 0.9;
const LINE: f32 = 0.1;

const SEPARATOR: char = '\u{1f}';

pub enum Request {
    Tree,
    Action(ActionRequest),
}

pub struct Access {
    adapter: platform::Adapter,
    title: String,
    updated: Instant,
    outdated: bool,
}

impl Access {
    pub fn new(adapter: platform::Adapter, title: String) -> Self {
        Self { adapter, title, updated: Instant::now(), outdated: false }
    }

    #[cfg(not(target_os = "android"))]
    pub fn window_event(
        &mut self,
        window: &winit::window::Window,
        event: &winit::event::WindowEvent,
    ) {
        self.adapter.process_event(window, event);
    }

    pub fn update(&mut self, root: &Root, scale: f64, changed: bool) {
        self.outdated |= changed;
        if self.outdated && (!root.needs_frame() || self.updated.elapsed() >= PAUSE) {
            self.outdated = false;
            self.updated = Instant::now();
            self.send(root, scale);
        }
    }

    pub fn handle(&mut self, request: Request, root: &mut Root, scale: f64) {
        match request {
            Request::Tree => self.send(root, scale),
            Request::Action(request) => act(root, request),
        }
    }

    fn send(&mut self, root: &Root, scale: f64) {
        self.adapter.update_if_active(|| tree(root, &self.title, scale));
    }
}

#[derive(Clone)]
struct Handler(EventLoopProxy<Message>);

impl Handler {
    fn send(&self, request: Request) {
        _ = self.0.send_event(Message::Access(request));
    }
}

impl ActivationHandler for Handler {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.send(Request::Tree);
        None
    }
}

impl ActionHandler for Handler {
    fn do_action(&mut self, request: ActionRequest) {
        self.send(Request::Action(request));
    }
}

#[cfg(not(target_os = "android"))]
pub mod platform {
    use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
    use winit::window::Window;

    use super::{DeactivationHandler, Handler, Message};

    pub use accesskit_winit::Adapter;

    impl DeactivationHandler for Handler {
        fn deactivate_accessibility(&mut self) {}
    }

    pub fn adapter(
        event_loop: &ActiveEventLoop,
        window: &Window,
        proxy: &EventLoopProxy<Message>,
    ) -> Adapter {
        let handler = || Handler(proxy.clone());
        Adapter::with_direct_handlers(event_loop, window, handler(), handler(), handler())
    }
}

#[cfg(target_os = "android")]
pub mod platform {
    use winit::event_loop::EventLoopProxy;

    use super::{Handler, Message};
    use crate::android::Bridge;

    pub use accesskit_android::InjectingAdapter as Adapter;

    pub fn adapter(bridge: &Bridge, proxy: &EventLoopProxy<Message>) -> Option<Adapter> {
        bridge.accessibility(Handler(proxy.clone()), Handler(proxy.clone()))
    }
}

fn act(root: &mut Root, request: ActionRequest) {
    let elements = root.elements();
    let is_target = |e: &&Element| e.id == request.target_node.0 && is_in_reach(e);
    let Some(element) = elements.iter().find(is_target) else { return };
    let step = |root: &mut Root, direction: f32| {
        let Some(range) = element.semantics.range else { return };
        let step = if range.step > 0.0 { range.step } else { (range.max - range.min) / 20.0 };
        root.set_value(element, range.value + direction * step);
    };
    if let Some((axis, sign)) = direction(request.action, element.rtl) {
        let line = matches!(request.data, Some(ActionData::ScrollUnit(ScrollUnit::Item)));
        return root.scroll(element, axis, sign * if line { LINE } else { PAGE });
    }
    match (request.action, request.data) {
        (Action::ScrollIntoView, _) => root.reveal(element),
        (Action::Click, _) => root.activate(element),
        (Action::ShowContextMenu | Action::CustomAction, _) => root.long_click(element),
        (Action::Focus, _) => root.focus(element),
        (Action::Increment, _) => step(root, 1.0),
        (Action::Decrement, _) => step(root, -1.0),
        (Action::SetValue, Some(ActionData::NumericValue(value))) => {
            root.set_value(element, value as f32);
        }
        (Action::SetValue, Some(ActionData::Value(text))) => root.enter_text(element, &text),
        _ => {}
    }
}

const SCROLLING: [Action; 4] =
    [Action::ScrollUp, Action::ScrollDown, Action::ScrollLeft, Action::ScrollRight];

fn direction(action: Action, rtl: bool) -> Option<(Axis, f32)> {
    let end = if rtl && !cfg!(target_os = "android") { -1.0 } else { 1.0 };
    Some(match action {
        Action::ScrollUp => (Axis::Vertical, -1.0),
        Action::ScrollDown => (Axis::Vertical, 1.0),
        Action::ScrollLeft => (Axis::Horizontal, -end),
        Action::ScrollRight => (Axis::Horizontal, end),
        _ => return None,
    })
}

fn is_in_reach(element: &Element) -> bool {
    !element.behind || element.focused
}

fn tree(root: &Root, title: &str, scale: f64) -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    window.set_label(title);
    let size = root.size();
    window.set_bounds(pixels(size.to_rect(), scale));
    let elements = root.elements();
    let mut nodes: Vec<(NodeId, Node)> = Vec::with_capacity(elements.len() + 1);
    let mut places = Vec::with_capacity(elements.len());
    let mut focus = WINDOW;
    for element in &elements {
        let is_missing = cfg!(target_os = "android") && !element.in_view && !element.focused;
        if is_missing || !is_in_reach(element) {
            places.push(None);
            continue;
        }
        let id = NodeId(element.id);
        let parent = element.parent.and_then(|parent| places[parent]);
        parent.map_or(&mut window, |at: usize| &mut nodes[at].1).push_child(id);
        places.push(Some(nodes.len()));
        nodes.push((id, node(element, scale)));
        if element.focused {
            focus = id;
        }
    }
    nodes.push((WINDOW, window));
    TreeUpdate { nodes, tree: Some(TreeInfo::new(WINDOW)), tree_id: TreeId::ROOT, focus }
}

fn pixels(rect: material3_ui::Rect, scale: f64) -> Rect {
    let [x0, y0, x1, y1] =
        [rect.x0, rect.y0, rect.x1, rect.y1].map(|v| (f64::from(v) * scale).round());
    Rect { x0, y0, x1, y1 }
}

fn node(element: &Element, scale: f64) -> Node {
    let semantics = &element.semantics;
    let role = role(element);
    let mut node = Node::new(role);
    node.set_bounds(pixels(element.visible, scale));

    let mut label = element.label().to_owned();
    let details = semantics.error.iter().chain(&semantics.description);
    let details = details.map(|text| &**text).collect::<Vec<_>>().join(", ");
    if !details.is_empty() {
        if cfg!(target_os = "android") {
            label = if label.is_empty() { details } else { label + ", " + &details };
        } else {
            node.set_description(details);
        }
    }
    if cfg!(target_os = "android") && element.can_long_click() && !semantics.disabled {
        let long_click = element.long_click_label().unwrap_or_default();
        label = format!("{label}{SEPARATOR}{}{SEPARATOR}{long_click}", element.id);
    }
    if semantics.error.is_some() {
        node.set_invalid(Invalid::True);
    }
    if role == Role::Label {
        node.set_value(label);
    } else if !label.is_empty() {
        node.set_label(label);
    }
    if let Some(value) = &element.value {
        node.set_value(&**value);
    }
    if let Some(toggled) = semantics.toggled {
        node.set_toggled(match toggled {
            Toggle::Off => Toggled::False,
            Toggle::On => Toggled::True,
            Toggle::Mixed => Toggled::Mixed,
        });
    }
    if let Some(selected) = semantics.selected {
        node.set_selected(selected);
    }
    if let Some(expanded) = semantics.expanded {
        node.set_expanded(expanded);
    }
    if let Some(range) = semantics.range {
        node.set_numeric_value(range.value.into());
        node.set_min_numeric_value(range.min.into());
        node.set_max_numeric_value(range.max.into());
        if range.step > 0.0 {
            node.set_numeric_value_step(range.step.into());
        }
    }
    for axis in [Axis::Horizontal, Axis::Vertical] {
        let Some((offset, max)) = element.scroll(axis) else { continue };
        let (offset_px, max_px) = (f64::from(offset) * scale, f64::from(max) * scale);
        if axis == Axis::Horizontal {
            node.set_scroll_x(offset_px);
            node.set_scroll_x_min(0.0);
            node.set_scroll_x_max(max_px);
        } else {
            node.set_scroll_y(offset_px);
            node.set_scroll_y_min(0.0);
            node.set_scroll_y_max(max_px);
        }
        for action in SCROLLING {
            let possible = match direction(action, element.rtl) {
                Some((along, sign)) if along == axis => {
                    if sign > 0.0 {
                        offset < max
                    } else {
                        offset > 0.0
                    }
                }
                _ => false,
            };
            if possible {
                node.add_action(action);
            }
        }
        node.set_clips_children();
        node.add_child_action(Action::ScrollIntoView);
    }
    match role {
        Role::Dialog => node.set_modal(),
        Role::Status => node.set_live(Live::Polite),
        _ => {}
    }

    if semantics.disabled {
        node.set_disabled();
        return node;
    }
    if element.can_click() {
        node.add_action(Action::Click);
    }
    if element.can_long_click() {
        node.add_action(Action::ShowContextMenu);
    }
    if let Some(label) = element.long_click_label() {
        node.add_action(Action::CustomAction);
        node.push_custom_action(CustomAction { id: 0, description: label.into() });
    }
    if element.can_focus() {
        node.add_action(Action::Focus);
    }
    if element.is_editable() {
        node.add_action(Action::SetValue);
    }
    if semantics.on_set.is_some() {
        for action in [Action::SetValue, Action::Increment, Action::Decrement] {
            node.add_action(action);
        }
    }
    node
}

fn role(element: &Element) -> Role {
    use material3_ui::Role as R;
    let Some(role) = element.semantics.role else {
        return match element {
            e if e.can_click() => Role::Button,
            e if e.can_scroll() => Role::ScrollView,
            e if e.label().is_empty() => Role::GenericContainer,
            _ => Role::Label,
        };
    };
    match role {
        R::Button => Role::Button,
        R::Checkbox => Role::CheckBox,
        R::Switch => Role::Switch,
        R::RadioButton => Role::RadioButton,
        R::Tab => Role::Tab,
        R::Image => Role::Image,
        R::Slider => Role::Slider,
        R::ProgressIndicator => Role::ProgressIndicator,
        R::TextField if element.is_secret() => Role::PasswordInput,
        R::TextField if element.is_multiline() => Role::MultilineTextInput,
        R::TextField => Role::TextInput,
        R::Dialog => Role::Dialog,
        R::Heading => Role::Heading,
        R::ListItem => Role::ListItem,
        R::Menu => Role::Menu,
        R::MenuItem => Role::MenuItem,
        R::Tooltip => Role::Tooltip,
        R::Navigation => Role::Navigation,
        R::RadioGroup => Role::RadioGroup,
        R::TabList => Role::TabList,
        R::List => Role::List,
        R::Link => Role::Link,
        R::ComboBox if element.is_editable() => Role::EditableComboBox,
        R::ComboBox => Role::ComboBox,
        R::Toolbar => Role::Toolbar,
        R::ScrollBar => Role::ScrollBar,
        R::Status => Role::Status,
    }
}
