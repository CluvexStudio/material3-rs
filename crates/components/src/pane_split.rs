use std::rc::Rc;

use material3_locale::Label;
use material3_ui::{Anim, Axis, Click, Drag, Key, Modifier, Role, Semantics, State, Ui, Val};

use crate::drag_handle::{DragHandleStyles, bar, touch_area};
use crate::pane_places::SPRING;
use crate::panes::Pane;
use crate::theme::Material;

const KEY_STEP: f32 = 16.0;
const FLING: f32 = 76.0;

/// A place of the border between two panes. It is limited to the width of the scaffold.
#[doc(alias = "PaneExpansionAnchor")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplitAt {
    /// A part of the width of the scaffold, from 0.0 at its start to 1.0 at its end.
    Fraction(f32),
    /// A distance from the start of the scaffold in dp.
    Start(f32),
    /// A distance from the end of the scaffold in dp.
    End(f32),
}

impl SplitAt {
    fn of(self, width: f32) -> f32 {
        let at = match self {
            Self::Fraction(fraction) => width * fraction,
            Self::Start(distance) => distance,
            Self::End(distance) => width - distance,
        };
        at.min(width).max(0.0)
    }
}

/// The places of the borders between the panes of a [`PaneScaffold`](crate::PaneScaffold).
///
/// There is one place for every two panes. The application can read, store and change them.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let split = PaneSplit::new(ui);
/// let panes = Panes::list_detail().navigator::<u32>(ui);
/// Button::text("Equal widths")
///     .on_click(move || split.set(Pane::LIST, Pane::DETAIL, SplitAt::Fraction(0.5)))
///     .show(ui);
/// PaneScaffold::new(panes)
///     .list(|ui| ui.text("Messages"))
///     .detail(|ui| ui.text("Message"))
///     .resizable()
///     .split(split)
///     .show(ui);
/// # }
/// ```
#[doc(alias = "PaneExpansionState")]
#[derive(Clone, Copy, PartialEq)]
pub struct PaneSplit {
    chosen: State<[Option<SplitAt>; 3]>,
    at: Anim<f32>,
    moves: State<Option<Pane>>,
}

impl PaneSplit {
    /// Creates the state and keeps it in the interface. No border has a place of its own at first.
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>) -> Self {
        ui.component(|ui| Self {
            chosen: ui.remember(|| [None; 3]),
            at: ui.anim(0.0),
            moves: ui.remember(|| None),
        })
    }

    /// Returns the place of the border between two panes.
    ///
    /// With `None` the border follows from the widths of the panes.
    pub fn get(self, a: Pane, b: Pane) -> Option<SplitAt> {
        self.chosen.with(|chosen| chosen[missing(a, b) as usize])
    }

    /// Sets the place of the border between two panes.
    ///
    /// With `None` the border follows from the widths of the panes again.
    pub fn set(self, a: Pane, b: Pane, at: impl Into<Option<SplitAt>>) {
        let (missing, at) = (missing(a, b) as usize, at.into());
        if self.chosen.peek_with(|chosen| chosen[missing] != at) {
            self.chosen.update(|chosen| chosen[missing] = at);
        }
    }

    pub(crate) fn place(self, missing: Pane, width: f32) -> Option<(f32, bool)> {
        if self.moves.get() == Some(missing) {
            return Some((self.at.get().min(width).max(0.0), true));
        }
        let chosen = self.chosen.with(|chosen| chosen[missing as usize]);
        chosen.map(|at| (at.of(width), false))
    }
}

fn missing(a: Pane, b: Pane) -> Pane {
    Pane::ALL.into_iter().find(|pane| ![a, b].contains(pane)).expect("there are three")
}

#[derive(Clone)]
pub(crate) struct Border {
    pub split: PaneSplit,
    pub panes: [Pane; 2],
    pub stops: Rc<[SplitAt]>,
    pub measured: State<(f32, f32)>,
}

impl Border {
    fn missing(&self) -> Pane {
        missing(self.panes[0], self.panes[1])
    }

    fn width(&self) -> f32 {
        self.measured.peek().1
    }

    fn target(&self) -> f32 {
        let moves = self.split.moves.peek() == Some(self.missing());
        if moves { self.split.at.target() } else { self.measured.peek().0 }
    }

    fn start(&self) -> f32 {
        let at = self.measured.peek().0;
        self.split.at.snap_to(at);
        self.split.moves.set(Some(self.missing()));
        at
    }

    fn rest(&self, at: SplitAt) {
        self.stop();
        self.split.set(self.panes[0], self.panes[1], at);
    }

    fn stop(&self) {
        if self.split.moves.peek() == Some(self.missing()) {
            self.split.moves.set(None);
        }
    }

    fn describe(&self, at: f32) -> SplitAt {
        let [first, second] = self.panes;
        if first as usize > second as usize {
            SplitAt::Start(at)
        } else {
            SplitAt::End(self.width() - at)
        }
    }

    fn release(&self, velocity: f32) {
        let (width, at) = (self.width(), self.split.at.peek());
        let distance = |stop: &SplitAt| {
            let way = stop.of(width) - at;
            let is_behind = velocity.abs() >= FLING && way * velocity < 0.0;
            way.abs() + if is_behind { width } else { 0.0 }
        };
        let closest = self.stops.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)));
        match closest {
            Some(&stop) => self.go_to(stop, velocity),
            None => self.rest(self.describe(at)),
        }
    }

    fn go_to(&self, stop: SplitAt, velocity: f32) {
        let border = self.clone();
        let to = stop.of(self.width());
        self.split.at.fling_to_then(to, velocity, SPRING, move || border.rest(stop));
    }

    fn move_to(&self, at: f32) {
        if self.stops.is_empty() {
            self.rest(self.describe(at.min(self.width()).max(0.0)));
            return;
        }
        let distance = |stop: &SplitAt| (stop.of(self.width()) - at).abs();
        let closest = self.stops.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)));
        if let Some(&stop) = closest {
            self.start();
            self.go_to(stop, 0.0);
        }
    }

    fn step(&self, forward: bool) -> f32 {
        let (now, width) = (self.target(), self.width());
        if self.stops.is_empty() {
            return if forward { now + KEY_STEP } else { now - KEY_STEP };
        }
        let places = self.stops.iter().map(|stop| stop.of(width));
        if forward {
            places.filter(|at| *at > now + 0.5).min_by(f32::total_cmp).unwrap_or(now)
        } else {
            places.filter(|at| *at < now - 0.5).max_by(f32::total_cmp).unwrap_or(now)
        }
    }

    fn end(&self, forward: bool) -> f32 {
        let places = self.stops.iter().map(|stop| stop.of(self.width()));
        if forward {
            places.max_by(f32::total_cmp).unwrap_or(self.width())
        } else {
            places.min_by(f32::total_cmp).unwrap_or(0.0)
        }
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, modifier: Modifier, styles: Option<DragHandleStyles>) {
        ui.key(self.missing(), |ui| {
            let interaction = ui.interaction();
            let styles = styles.unwrap_or_else(|| DragHandleStyles::new(&ui.theme()));
            let label = ui.label(Label::PaneDragHandle);
            let sign = if ui.is_rtl() { -1.0 } else { 1.0 };

            let border = self.clone();
            ui.on_dispose(move || border.stop());

            let border = self.clone();
            let semantics = Val::new(move || {
                let (at, width) = border.measured.get();
                let (percent, border) = (100.0 * at / width.max(1.0), border.clone());
                Semantics::role(Role::Slider)
                    .label(label)
                    .range(percent.round(), 0.0, 100.0)
                    .on_set(move |percent| border.move_to(border.width() * percent / 100.0))
            });

            let split = self.split;
            let (start, end) = (self.clone(), self.clone());
            let finger = ui.remember(|| 0.0);
            let drag = Drag::new(Axis::Horizontal, move |event| {
                finger.update(|at| *at += sign * event.delta.x);
                split.at.snap_to(finger.peek());
            });
            let drag = drag
                .interaction(interaction)
                .on_start(move |_| finger.set(start.start()))
                .on_end(move |velocity| end.release(sign * velocity.x));

            let keys = self.clone();
            let mut modifier = touch_area(modifier.semantics(semantics), interaction)
                .draggable(drag)
                .on_key(move |event| {
                    let forward = sign > 0.0;
                    let at = match event.key {
                        Key::Right => keys.step(forward),
                        Key::Left => keys.step(!forward),
                        Key::Home => keys.end(false),
                        Key::End => keys.end(true),
                        _ => return false,
                    };
                    if event.pressed {
                        keys.move_to(at);
                    }
                    true
                });
            modifier = if self.stops.is_empty() {
                modifier.focusable(interaction)
            } else {
                let click = Click::new(interaction, move || {
                    let (now, next) = (self.target(), self.step(true));
                    self.move_to(if next > now + 0.5 { next } else { self.end(false) });
                });
                modifier.click(click)
            };
            bar(ui, modifier, styles, interaction);
        });
    }
}
