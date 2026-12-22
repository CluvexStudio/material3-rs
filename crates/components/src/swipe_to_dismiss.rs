use std::rc::Rc;

use material3_ui::{
    Anchored, Axis, Constraints, Easing, MeasureCx, Modifier, Motion, Point, Stack, State, Ui, Val,
};

use crate::setters::{Slot, setters};

const DISTANCE: f32 = 56.0;
const FLING: f32 = 125.0;
const MOTION: Motion = Motion::tween(0.3, Easing::FAST_OUT_SLOW_IN);

#[doc(alias = "SwipeToDismissBoxValue")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeDirection {
    StartToEnd,
    EndToStart,
}

const DIRECTIONS: [SwipeDirection; 2] = [SwipeDirection::StartToEnd, SwipeDirection::EndToStart];

#[doc(alias = "SwipeToDismissBoxState")]
#[derive(Clone, Copy, PartialEq)]
pub struct SwipeState {
    position: Anchored<Option<SwipeDirection>>,
    direction: State<Option<SwipeDirection>>,
}

impl SwipeState {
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

    #[doc(alias = "dismissDirection")]
    pub fn direction(self) -> Option<SwipeDirection> {
        self.direction.get()
    }

    #[doc(alias = "targetValue")]
    pub fn target(self) -> Option<SwipeDirection> {
        self.position.target()
    }

    #[doc(alias = "requireOffset")]
    pub fn offset(self) -> f32 {
        self.position.offset()
    }

    pub fn progress(self) -> f32 {
        let direction = self.direction();
        direction.map_or(0.0, |_| self.position.progress(None, direction))
    }

    pub fn dismiss(self, direction: SwipeDirection) {
        self.position.animate_to(Some(direction), MOTION);
    }

    pub fn reset(self) {
        self.position.animate_to(None, MOTION);
    }
}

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

    #[doc(alias = "enableDismissFromStartToEnd")]
    pub fn start_to_end(
        self,
        background: impl FnOnce(&mut Ui<'_>) + 'a,
        on_dismiss: impl Fn() + 'static,
    ) -> Self {
        self.side(0, background, on_dismiss)
    }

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

    pub fn state(mut self, state: SwipeState) -> Self {
        self.state = Some(state);
        self
    }

    #[doc(alias = "positionalThreshold")]
    pub fn threshold(mut self, distance: fn(f32) -> f32) -> Self {
        self.threshold = distance;
        self
    }

    #[doc(alias = "gesturesEnabled")]
    pub fn gestures(mut self, enabled: bool) -> Self {
        self.gestures = enabled;
        self
    }

    setters!(modifier);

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
