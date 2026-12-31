use std::rc::Rc;

use material3_ui::{
    Anchored, Axis, Constraints, Easing, MeasureCx, Modifier, Motion, Point, Stack, State, Ui, Val,
};

use crate::setters::{Slot, setters};

const DISTANCE: f32 = 56.0;
const FLING: f32 = 125.0;
const MOTION: Motion = Motion::tween(0.3, Easing::FAST_OUT_SLOW_IN);

/// The direction in which a [`SwipeToDismiss`] is swiped.
#[doc(alias = "SwipeToDismissBoxValue")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeDirection {
    /// From the start to the end of the line, so to the right in left-to-right languages.
    StartToEnd,
    /// From the end to the start of the line.
    EndToStart,
}

const DIRECTIONS: [SwipeDirection; 2] = [SwipeDirection::StartToEnd, SwipeDirection::EndToStart];

/// The position of a [`SwipeToDismiss`], to read it and to move the content.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let swipe = SwipeState::new(ui);
/// SwipeToDismiss::new()
///     .state(swipe)
///     .end_to_start(|ui| ui.icon(icons::DELETE), || println!("deleted"))
///     .show(ui, |ui| ListItem::new("Old message").show(ui));
/// Button::text("Delete").on_click(move || swipe.dismiss(SwipeDirection::EndToStart)).show(ui);
/// # }
/// ```
#[doc(alias = "SwipeToDismissBoxState")]
#[derive(Clone, Copy, PartialEq)]
pub struct SwipeState {
    position: Anchored<Option<SwipeDirection>>,
    direction: State<Option<SwipeDirection>>,
}

impl SwipeState {
    /// Creates the state and keeps it in the interface.
    #[doc(alias = "rememberSwipeToDismissBoxState")]
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>) -> Self {
        ui.component(|ui| {
            let position = ui.anchored(None);
            let direction = ui.derive(move || match position.offset() {
                offset if offset > 0.0 => Some(SwipeDirection::StartToEnd),
                offset if offset < 0.0 => Some(SwipeDirection::EndToStart),
                _ => None,
            });
            Self { position, direction }
        })
    }

    /// Returns the direction in which the content is moved, or `None` if it is in its place.
    #[doc(alias = "dismissDirection")]
    pub fn direction(self) -> Option<SwipeDirection> {
        self.direction.get()
    }

    /// Returns the direction in which the content leaves or has left, or `None` if it stays.
    ///
    /// While the content is swiped, this is the closer one of the two.
    #[doc(alias = "targetValue")]
    pub fn target(self) -> Option<SwipeDirection> {
        self.position.target()
    }

    /// Returns how far the content is moved to the end of the line in dp.
    ///
    /// It is negative if the content is moved to the start.
    #[doc(alias = "requireOffset")]
    pub fn offset(self) -> f32 {
        self.position.offset()
    }

    /// Returns how far the content is moved, from 0.0 in its place to 1.0 when it has left.
    pub fn progress(self) -> f32 {
        let direction = self.direction();
        direction.map_or(0.0, |_| self.position.progress(None, direction))
    }

    /// Moves the content out of its place with an animation. The direction has to be one that the
    /// [`SwipeToDismiss`] allows.
    pub fn dismiss(self, direction: SwipeDirection) {
        self.position.animate_to(Some(direction), MOTION);
    }

    /// Moves the content back to its place with an animation.
    pub fn reset(self) {
        self.position.animate_to(None, MOTION);
    }
}

/// A container whose content is swiped to the side to remove it, usually an item of a list.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_there = ui.remember(|| true);
/// if is_there.get() {
///     SwipeToDismiss::new()
///         .end_to_start(|ui| ui.icon(icons::DELETE), move || is_there.set(false))
///         .show(ui, |ui| ListItem::new("Buy a lamp").show(ui));
/// }
/// # }
/// ```
#[doc(alias = "SwipeToDismissBox")]
#[must_use = "call `show` to add it"]
pub struct SwipeToDismiss<'a> {
    state: Option<SwipeState>,
    backgrounds: [Option<Slot<'a>>; 2],
    actions: [Option<Rc<dyn Fn()>>; 2],
    threshold: fn(f32) -> f32,
    gestures: bool,
    modifier: Modifier,
}

impl Default for SwipeToDismiss<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SwipeToDismiss<'a> {
    /// Creates the container. It cannot be swiped until a direction is set.
    pub fn new() -> Self {
        Self {
            state: None,
            backgrounds: [None, None],
            actions: [None, None],
            threshold: |_| DISTANCE,
            gestures: true,
            modifier: Modifier::new(),
        }
    }

    /// Allows swiping from the start to the end.
    ///
    /// `background` becomes visible behind the content. `on_dismiss` runs when the content has
    /// left.
    #[doc(alias = "enableDismissFromStartToEnd")]
    pub fn start_to_end(
        self,
        background: impl FnOnce(&mut Ui<'_>) + 'a,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        self.side(0, background, on_dismiss)
    }

    /// Allows swiping from the end to the start.
    ///
    /// `background` becomes visible behind the content. `on_dismiss` runs when the content has
    /// left.
    #[doc(alias = "enableDismissFromEndToStart")]
    pub fn end_to_start(
        self,
        background: impl FnOnce(&mut Ui<'_>) + 'a,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        self.side(1, background, on_dismiss)
    }

    fn side(
        mut self,
        i: usize,
        background: impl FnOnce(&mut Ui<'_>) + 'a,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        self.backgrounds[i] = Some(Box::new(background));
        self.actions[i] = Some(Rc::new(on_dismiss));
        self
    }

    /// Sets the state, to read and change the position from outside.
    pub fn state(mut self, state: SwipeState) -> Self {
        self.state = Some(state);
        self
    }

    /// Sets how far the content has to be swiped to leave when it is let go.
    ///
    /// `distance` receives the width of the content and returns the way, both in dp. The default is
    /// 56 dp. A fast swipe is enough on a shorter way.
    #[doc(alias = "positionalThreshold")]
    pub fn threshold(mut self, distance: fn(f32) -> f32) -> Self {
        self.threshold = distance;
        self
    }

    /// Sets whether the user can swipe. The default is `true`.
    #[doc(alias = "gesturesEnabled")]
    pub fn gestures(mut self, enabled: bool) -> Self {
        self.gestures = enabled;
        self
    }

    setters!(modifier);

    /// Adds the container with its content to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let state = self.state.unwrap_or_else(|| SwipeState::new(ui));
        let position = state.position.thresholds(self.threshold, FLING);
        let (actions, is_possible) = (self.actions.clone(), self.actions.map(|f| f.is_some()));
        ui.on_change(
            move || position.settled(),
            move |side| {
                if let Some(f) = side.and_then(|side| actions[side as usize].as_ref()) {
                    f();
                }
            },
        );

        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let content = cx.len() - 1;
            let size = cx.measure(content, c);
            for i in 0..content {
                cx.measure(i, Constraints::fixed(size));
                cx.place(i, 0.0, 0.0);
            }
            cx.place(content, 0.0, 0.0);
            if !cx.is_intrinsic() {
                let offsets = [size.width, -size.width];
                let sides = (0..2).filter(|i| is_possible[*i]);
                let sides = sides.map(|i| (Some(DIRECTIONS[i]), offsets[i]));
                position.set_anchors([(None, 0.0)].into_iter().chain(sides));
            }
            size
        };
        ui.layout(self.modifier, measure, |ui| {
            for (direction, background) in DIRECTIONS.into_iter().zip(self.backgrounds) {
                let Some(background) = background else { continue };
                let is_visible = Val::new(move || state.direction() == Some(direction));
                let modifier = Modifier::new().visible(is_visible);
                ui.key(direction as usize, |ui| {
                    Stack::new().modifier(modifier).stretch().show(ui, background);
                });
            }
            let mut modifier = Modifier::new()
                .offset(Val::new(move || Point::new(position.offset(), 0.0)))
                .inert(Val::new(move || position.settled().is_some()));
            if self.gestures {
                let drag = position.draggable(Axis::Horizontal, ui.is_rtl(), MOTION);
                modifier = modifier.draggable(drag);
            }
            Stack::new().modifier(modifier).stretch().show(ui, content);
        });
    }
}
