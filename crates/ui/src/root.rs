use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use material3_render::{Color, Point, Radii, Rect, Scene, Size};

use crate::hinge::Hinge;
use crate::input::{CursorIcon, Event};
use crate::layout::{Axis, Constraints};
use crate::modifier::Mod;
use crate::popup::Placement;
use crate::semantics::{Element, Semantics};
use crate::state::{self, Observer, Phase, untracked};
use crate::text::Fonts;
use crate::text_input::Editing;
use crate::tree::{Core, Node, NodeId, Reported};
use crate::ui::Ui;
use crate::{motion, tasks};

const MAX_PASSES: usize = 32;

const OUTLINE_CORNERS: f32 = 2.0;

/// An interface that takes events and draws scenes, independent of any window.
///
/// Whoever owns the window passes on its size and its events, calls [`frame`](Self::frame) for
/// every frame and draws the resulting [`Scene`]. Times are in seconds on any clock that does not
/// run backwards.
///
/// # Examples
///
/// ```
/// use material3_ui::*;
///
/// let mut root = Root::new(|ui| {
///     let text = TextSpec::new("Hello", TextStyle::default());
///     ui.text_node(Modifier::new().padding(16.0), text, Color::BLACK);
/// });
/// root.resize(Size::new(360.0, 640.0), 2.0);
/// if root.frame(0.0) {
///     assert_eq!(root.scene().size(), (720, 1280));
/// }
/// ```
pub struct Root {
    core: Core,
    scene: Scene,
    invalid: Vec<Observer>,
    outline: Option<Outline>,
}

struct Outline {
    element: u64,
    width: f32,
    color: Color,
}

impl Root {
    /// Creates an interface from the function that builds it. It runs for the first time in
    /// [`frame`](Self::frame).
    pub fn new(content: impl Fn(&mut Ui<'_>) + 'static) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let mut core = Core::new(NEXT.fetch_add(1, Ordering::Relaxed));
        core.set_scope(core.root, Rc::new(content));
        core.mark_scope(core.root);
        Self { core, scene: Scene::new(), invalid: Vec::new(), outline: None }
    }

    /// Sets the size of the window in dp and the number of pixels per dp.
    pub fn resize(&mut self, size: Size, scale: f32) {
        if self.core.window.peek() == size && self.core.scale == scale {
            return;
        }
        if self.core.scale != scale {
            self.core.scale = scale;
            self.core.forget_layouts();
        }
        self.core.window.set(size);
        self.core.nodes_mut().for_each(|node| node.recording = None);
        self.core.needs_draw = true;
        self.core.input.squeezed = true;
    }

    /// Returns the size of the window in dp.
    pub fn size(&self) -> Size {
        self.core.window.peek()
    }

    /// Sets the space at the edges of the window that is covered, for example by system bars, in
    /// dp.
    ///
    /// See [`Ui::safe_area`].
    pub fn set_safe_area(&mut self, left: f32, top: f32, right: f32, bottom: f32) {
        let covered = [left, top, right, bottom];
        if self.core.covered.peek() != covered {
            self.core.covered.set(covered);
            self.core.needs_draw = true;
            self.core.input.squeezed = true;
        }
    }

    /// Sets the hinges and folds that cross the window, see [`Ui::hinges`].
    pub fn set_hinges(&mut self, hinges: impl Into<Rc<[Hinge]>>) {
        self.core.hinges.set(hinges.into());
    }

    /// Sets whether the layout runs from right to left.
    pub fn set_rtl(&mut self, rtl: bool) {
        let root = self.core.root;
        self.core.rtl = rtl;
        self.core.node_mut(root).rtl = rtl;
        self.core.node_mut(root).scope.as_mut().expect("the root is a scope").rtl = rtl;
        self.core.mark_layout(root);
        self.core.mark_scope(root);
    }

    /// Passes an event to the interface and returns whether something reacted to it.
    ///
    /// `now` is the time of the event.
    pub fn handle(&mut self, event: Event, now: f64) -> bool {
        self.core.input.time = now;
        self.core.now = self.core.now.max(now);
        self.core.handle(event)
    }

    /// Advances animations to the time `now`, updates the interface and draws it if something has
    /// changed.
    ///
    /// Returns whether there is a new [`scene`](Self::scene).
    pub fn frame(&mut self, now: f64) -> bool {
        let core = &mut self.core;
        core.now = core.now.max(now);
        let now = core.now;
        motion::tick(now);
        if core.clock.has_observers() {
            core.clock.set(now);
        } else {
            core.clock.set_quietly(now);
        }
        tasks::fire_timers(now);
        core.advance_glides();
        core.advance_gestures();
        core.mask_passwords();
        if core.redraw_at.is_some_and(|t| t <= now) {
            core.needs_draw = true;
        }
        self.update();
        if !self.core.needs_draw {
            return false;
        }
        let size = self.core.window.peek();
        let scale = self.core.scale;
        let pixels = |v: f32| (v * scale).round() as u32;
        self.scene.begin(pixels(size.width), pixels(size.height), scale);
        self.core.paint(&mut self.scene);
        if let Some(Outline { element, width, color }) = self.outline
            && let Some(element) = self.elements().iter().find(|e| e.id == element && e.in_view)
        {
            let corners = Radii::all(OUTLINE_CORNERS);
            self.scene.stroke_rrect(element.visible, corners, width, &color.into());
        }
        self.scene.finish();
        true
    }

    fn update(&mut self) {
        for _ in 0..MAX_PASSES {
            let core = &mut self.core;
            core.tasks.run();
            state::take_invalidations(core.id, &mut self.invalid);
            for Observer { node, phase, .. } in self.invalid.drain(..) {
                match phase {
                    Phase::Draw => {
                        core.forget_drawing(node);
                        core.needs_draw = true;
                    }
                    Phase::Watch => core.run_watcher(node),
                    Phase::Layout => core.mark_layout(node),
                    Phase::Compose => core.mark_scope(node),
                }
            }
            if state::has_invalidations(core.id) {
                continue;
            }
            if !core.dirty_scopes.is_empty() {
                core.recompose_dirty();
                core.renew_input();
                core.run_effects();
                continue;
            }
            if core.run_effects() {
                continue;
            }
            if core.layout() {
                core.renew_input();
                core.report();
                core.update_hover();
                continue;
            }
            core.take_requests();
            core.follow_caret();
            if !(state::has_invalidations(core.id) || core.tasks.has_work() || core.has_requests())
            {
                break;
            }
        }
    }

    /// Returns whether [`frame`](Self::frame) should be called again as soon as possible.
    pub fn needs_frame(&self) -> bool {
        let core = &self.core;
        core.needs_draw
            || !core.dirty_scopes.is_empty()
            || !core.effects.is_empty()
            || core.has_glides()
            || core.clock.has_observers()
            || core.tasks.has_work()
            || motion::is_animating()
            || state::has_invalidations(core.id)
            || core.has_requests()
    }

    /// Returns the time at which [`frame`](Self::frame) has to be called even if nothing happens
    /// until then.
    pub fn deadline(&self) -> Option<f64> {
        let core = &self.core;
        let unmasked = core.input.unmasked.map(|(_, until)| until);
        let times = [core.gesture_deadline(), core.redraw_at, unmasked, tasks::next_timer()];
        times.into_iter().flatten().min_by(f64::total_cmp)
    }

    /// Returns the fonts, for example to register one.
    pub fn fonts(&mut self) -> &mut Fonts {
        &mut self.core.fonts
    }

    /// Returns the scene that [`frame`](Self::frame) has drawn last.
    pub fn scene(&mut self) -> &mut Scene {
        &mut self.scene
    }

    /// Returns the mouse cursor for the current position of the mouse.
    pub fn cursor(&self) -> CursorIcon {
        self.core.input.cursor
    }

    /// Returns the bounds of the text cursor in the window in dp, for placing the window of an
    /// input method.
    ///
    /// `None` means that no text is being edited.
    pub fn text_input_area(&self) -> Option<Rect> {
        let (node, input) = self.core.text_input().filter(|(_, input)| !input.read_only)?;
        let level = self.core.node(node).mods.len();
        Some(self.core.to_window(node, level).map_rect(&input.caret_rect()))
    }

    /// Returns what an input method has to know about the text that is being edited.
    pub fn editing(&self) -> Option<Editing> {
        let (_, input) = self.core.text_input().filter(|(_, input)| !input.read_only)?;
        Some(input.editing())
    }

    /// Returns whether something would react to [`Event::Back`].
    pub fn can_go_back(&self) -> bool {
        self.core.can_go_back()
    }

    /// Returns whether the area behind the status bar is dark, or `None` if no [`Ui::status_bar`]
    /// says so.
    pub fn status_bar(&self) -> Option<bool> {
        self.core.status_bars.last().map(|is_dark| is_dark.peek())
    }

    /// Calls `wake`, from any thread, when a message or a task needs a new frame.
    pub fn on_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.core.tasks.on_wake(wake);
    }

    /// Returns all elements with a meaning, for screen readers and tests.
    ///
    /// A surrounding element comes before those inside of it.
    pub fn elements(&self) -> Vec<Element> {
        self.core.elements()
    }

    fn current(&self, element: &Element) -> Option<Element> {
        self.elements().into_iter().find(|now| now.id == element.id)
    }

    /// Clicks an element, if it reacts to clicks.
    pub fn activate(&mut self, element: &Element) {
        if let Some(click) = self.current(element).and_then(|now| now.click) {
            click();
        }
    }

    /// Performs the long press of an element, if it reacts to one.
    pub fn long_click(&mut self, element: &Element) {
        if let Some((long_click, _)) = self.current(element).and_then(|now| now.long_click) {
            long_click();
        }
    }

    /// Moves the focus to an element, if it can take it.
    pub fn focus(&mut self, element: &Element) {
        if let Some(interaction) = self.current(element).and_then(|now| now.interaction) {
            interaction.request_focus();
        }
    }

    /// Sets the value of an element with [`Semantics::on_set`], limited to its range.
    pub fn set_value(&mut self, element: &Element, value: f32) {
        let Some(Semantics { on_set: Some(set), range, .. }) =
            self.current(element).map(|now| now.semantics)
        else {
            return;
        };
        (set.0)(range.map_or(value, |range| value.min(range.max).max(range.min)));
    }

    /// Scrolls the content of an element by a part of its visible extent. Negative values move
    /// back.
    pub fn scroll(&mut self, element: &Element, axis: Axis, part: f32) {
        let Some(now) = self.current(element) else { return };
        if let Some(scroller) = now.scroller(axis) {
            let size = axis.main(now.bounds.size());
            scroller.target.glide_by(scroller.forward() * part * size);
        }
    }

    /// Scrolls an element into view.
    pub fn reveal(&mut self, element: &Element) {
        let id = NodeId::from_u64(element.id);
        if self.core.get(id).is_some_and(Node::is_laid_out) {
            self.core.reveal(id);
        }
    }

    /// Draws a frame of `width` dp around an element, or removes it with `None`.
    ///
    /// A screen reader can show with it where it is.
    pub fn outline(&mut self, element: Option<&Element>, width: f32, color: Color) {
        self.outline = element.map(|element| Outline { element: element.id, width, color });
        self.core.needs_draw = true;
    }

    /// Replaces the text of a text field as if the user had entered it.
    pub fn enter_text(&mut self, element: &Element, text: &str) {
        let Some(now) = self.current(element).filter(Element::is_editable) else { return };
        if let Some(input) = &now.input {
            input.enter(&mut self.core.fonts, text);
        }
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.core.dispose(self.core.root);
            self.core.run_effects();
        }
    }
}

impl Core {
    fn scope_mut(&mut self, id: NodeId) -> Option<&mut crate::tree::Scope> {
        self.get(id)?;
        self.node_mut(id).scope.as_deref_mut()
    }

    fn mark_scope(&mut self, id: NodeId) {
        if let Some(scope) = self.scope_mut(id).filter(|scope| !scope.dirty) {
            scope.dirty = true;
            self.dirty_scopes.push(id);
        }
    }

    fn recompose_dirty(&mut self) {
        let mut scopes = std::mem::take(&mut self.dirty_scopes);
        if scopes.len() > 1 {
            scopes.sort_by_cached_key(|&id| self.depth(id));
        }
        for id in scopes {
            if self.scope_mut(id).is_some_and(|scope| scope.dirty) {
                self.recompose(id);
            }
        }
    }

    fn depth(&self, id: NodeId) -> usize {
        let mut depth = 0;
        let mut at = id;
        while let Some(node) = self.get(at) {
            depth += 1;
            at = node.parent;
        }
        depth
    }

    fn layout(&mut self) -> bool {
        let window = self.window.peek();
        let full = Constraints::fixed(window);
        let [left, top, right, bottom] = self.covered.peek();
        let area = Rect::new(
            left,
            top,
            (window.width - right).max(left),
            (window.height - bottom).max(top),
        );
        let mut changed = false;
        let needs_layout = |core: &Core, id: NodeId, c: Constraints| {
            let node = core.node(id);
            node.dirty || node.constraints != Some(c)
        };
        if needs_layout(self, self.root, full) {
            self.measure(self.root, full);
            changed = true;
        }
        for id in self.popups.clone() {
            let Some(node) = self.get(id) else { continue };
            let popup = node.popup.clone().expect("listed as a popup");
            let rtl = node.rtl;
            let around = self.layout_ancestor(node.parent);
            let (anchor, visible) = (self.content_rect(around), self.visible_rect(around));
            let size = Size::ZERO;
            let mut placement = Placement { anchor, visible, window, area, size, rtl };
            let c = match &popup.max_size {
                _ if popup.fill => full,
                None => Constraints::up_to(area.size()),
                Some(max_size) => {
                    let Size { width, height } = untracked(|| max_size(&placement));
                    let max = Size::new(width.min(area.width()), height.min(area.height()));
                    Constraints::up_to(max)
                }
            };
            if needs_layout(self, id, c) {
                self.measure(id, c);
                changed = true;
            }
            placement.size = self.node(id).size;
            let at = untracked(|| (popup.place)(&placement));
            let at = Point::new(self.round(at.x), self.round(at.y));
            if self.node(id).position != at {
                self.node_mut(id).position = at;
                self.needs_draw = true;
            }
        }
        changed
    }

    fn report(&mut self) {
        let mut reporters = std::mem::take(&mut self.reporters);
        reporters.retain(|&id| {
            let Some(node) = self.get(id) else { return false };
            let mods = node.mods.clone();
            let mut any = false;
            for (i, m) in mods.iter().enumerate() {
                let own = self.node(id).level_size(i).to_rect();
                let now = match m {
                    Mod::OnSize(_) => Some(Reported::Place(own)),
                    Mod::OnPlaced(_) => Some(Reported::Place(self.to_window(id, i).map_rect(&own))),
                    Mod::OnText(_) => self.text_layout_id(id).map(Reported::Text),
                    _ => continue,
                };
                any = true;
                let reported = &mut self.node_mut(id).reported;
                reported.resize(reported.len().max(i + 1), None);
                if std::mem::replace(&mut reported[i], now) == now {
                    continue;
                }
                match (m, now) {
                    (Mod::OnSize(f), Some(Reported::Place(rect))) => f(rect.size()),
                    (Mod::OnPlaced(f), Some(Reported::Place(rect))) => f(rect),
                    (Mod::OnText(f), _) => {
                        if let Some(layout) = self.laid_out_text(id) {
                            f(&layout);
                        }
                    }
                    _ => {}
                }
            }
            any
        });
        reporters.append(&mut self.reporters);
        self.reporters = reporters;
    }

    fn forget_layouts(&mut self) {
        for node in self.nodes_mut() {
            node.dirty = true;
            node.constraints = None;
        }
        self.needs_draw = true;
    }
}
