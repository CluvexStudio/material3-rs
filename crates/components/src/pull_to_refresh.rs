use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;
use std::rc::Rc;

use material3_tokens::{ColorKey, elevation, loading_indicator as loading};
use material3_ui::{
    Affine, Align, Anim, Axis, Color, Insets, Layer, Modifier, Motion, NestedScroll, Path, Point,
    ScrollSource, Shape, Stack, Stroke, Ui, Val, untracked,
};

use crate::loading_indicator::LoadingIndicator;
use crate::progress::{self, CircularProgress};
use crate::setters::setters;
use crate::theme::Material;

const THRESHOLD: f32 = 80.0;
const RESISTANCE: f32 = 0.5;

const CONTAINER_SIZE: f32 = 40.0;
const SPINNER_SIZE: f32 = 16.0;
const STROKE: Stroke = Stroke::new(2.5);
const ARC_START: f32 = 0.4;
const MAX_ARC: f32 = 0.8;
const ARC_RADIUS: f32 = 6.75;
const ARROW_SIZE: f32 = 5.0;
const ARROW_LAG: f32 = 0.018 * TAU;
const WEAK: f32 = 0.3;

/// A container that loads its content again when the user pulls it down.
///
/// The content has to scroll vertically.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_loading = ui.remember(|| false);
/// PullToRefresh::new(is_loading.get()).on_refresh(move || is_loading.set(true)).show(ui, |ui| {
///     LazyList::column(20).show(ui, |ui, i| ListItem::new(format!("Message {i}")).show(ui));
/// });
/// # }
/// ```
#[must_use = "call `show` to add the content"]
#[doc(alias = "PullToRefreshBox")]
pub struct PullToRefresh<'a> {
    on_refresh: Option<Rc<dyn Fn()>>,
    enabled: bool,
    modifier: Modifier,
    usual: Indicator,
    other: Option<Box<dyn FnOnce(&mut Ui<'_>, Val<f32>) + 'a>>,
}

impl<'a> PullToRefresh<'a> {
    /// Creates the container. While `refreshing` is `true`, the indicator stays visible.
    pub fn new(refreshing: bool) -> Self {
        Self {
            on_refresh: None,
            enabled: true,
            modifier: Modifier::new(),
            usual: Indicator {
                refreshing,
                threshold: THRESHOLD,
                morphing: false,
                color: None,
                container_color: None,
            },
            other: None,
        }
    }

    setters!(modifier);

    /// Calls `f` when the content is pulled far enough and let go. It does not run while
    /// refreshing.
    ///
    /// The application then sets `refreshing` until the new content is there.
    pub fn on_refresh(mut self, f: impl Fn() + 'static) -> Self {
        self.on_refresh = Some(Rc::new(f));
        self
    }

    /// Sets whether the content can be pulled. The default is `true`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Shows a [`LoadingIndicator`] with changing shapes instead of a circle.
    pub fn loading_indicator(mut self) -> Self {
        self.usual.morphing = true;
        self
    }

    /// Sets the color of the indicator. By default it follows from the theme.
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.usual.color = Some(color.into());
        self
    }

    /// Sets the color of the container of the indicator. By default it follows from the theme.
    pub fn container_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.usual.container_color = Some(color.into());
        self
    }

    /// Sets how far the indicator has to be pulled in dp. The default is 80 dp.
    ///
    /// The finger moves twice as far as the indicator.
    pub fn threshold(mut self, distance: f32) -> Self {
        self.usual.threshold = distance;
        self
    }

    /// Sets your own indicator, which is placed over the content.
    ///
    /// It receives how far the content is pulled: 0.0 at rest, 1.0 at the threshold and at most
    /// 2.0. While refreshing the value is 1.0.
    pub fn indicator(mut self, indicator: impl FnOnce(&mut Ui<'_>, Val<f32>) + 'a) -> Self {
        self.other = Some(Box::new(indicator));
        self
    }

    /// Adds the container with its content to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let Indicator { refreshing, threshold, .. } = self.usual;
        let shown = ui.anim(refreshing as u8 as f32);
        let pull = ui.memo((), |_| Pull {
            shown,
            distance: Cell::new(0.0),
            threshold: Cell::new(threshold),
            on_refresh: RefCell::new(None),
        });
        pull.threshold.set(threshold);
        pull.on_refresh.replace(self.on_refresh.filter(|_| self.enabled && !refreshing));
        let changed = pull.clone();
        ui.effect(refreshing, move || {
            changed.distance.set(0.0);
            shown.animate_to(refreshing as u8 as f32, Motion::DEFAULT);
        });

        Stack::new().modifier(self.modifier.nested_scroll(pull)).show(ui, |ui| {
            content(ui);
            match self.other {
                Some(indicator) => indicator(ui, shown.into()),
                None => ui.scope(move |ui| {
                    if ui.derive(move || shown.get() > 0.0).get() || refreshing {
                        self.usual.show(ui, shown);
                    }
                }),
            }
        });
    }
}

struct Indicator {
    refreshing: bool,
    threshold: f32,
    morphing: bool,
    color: Option<Val<Color>>,
    container_color: Option<Val<Color>>,
}

impl Indicator {
    fn show(&self, ui: &mut Ui<'_>, shown: Anim<f32>) {
        let theme = ui.theme();
        let (size, color, container_color, elevation) = if self.morphing {
            (
                loading::CONTAINER_HEIGHT,
                loading::CONTAINED_ACTIVE_COLOR,
                loading::CONTAINED_CONTAINER_COLOR,
                elevation::LEVEL0,
            )
        } else {
            (
                CONTAINER_SIZE,
                ColorKey::OnSurfaceVariant,
                ColorKey::SurfaceContainerHigh,
                elevation::LEVEL2,
            )
        };
        let or_theme = |color: &Option<Val<Color>>, key| {
            color.clone().unwrap_or_else(|| theme.color(key).into())
        };
        let color = or_theme(&self.color, color);
        let container_color = or_theme(&self.container_color, container_color);

        let (threshold, morphing) = (self.threshold, self.morphing);
        let place = Val::new(move || {
            let shown = shown.get();
            let turns = if morphing { (shown - 1.0).max(0.0) / 2.0 } else { 0.0 };
            Layer {
                translation: Point::new(0.0, shown * threshold - size),
                rotation: -turns * TAU,
                ..Layer::default()
            }
        });
        let container = Modifier::new()
            .layer(place)
            .square(size)
            .shadow(elevation, Shape::PILL)
            .background(container_color, Shape::PILL);
        let edge = Insets { top: ui.safe_area().top, ..Insets::ZERO };
        let area = Modifier::new().match_parent().padding(edge).clip(Shape::RECT);
        let fade = theme.motion.default_effects;
        Stack::new().modifier(area).align(Align::TOP_CENTER).show(ui, |ui| {
            Stack::new().modifier(container).align(Align::CENTER).show(ui, |ui| {
                ui.presence(!self.refreshing, fade, fade, |ui, visible| {
                    let modifier = Modifier::new().alpha(visible);
                    if self.morphing {
                        let indicator = LoadingIndicator::determinate(shown);
                        indicator.color(color.clone()).modifier(modifier).show(ui);
                    } else {
                        arrow(ui, shown, color.clone(), modifier);
                    }
                });
                ui.presence(self.refreshing, fade, fade, |ui, visible| {
                    let modifier = Modifier::new().alpha(visible);
                    if self.morphing {
                        LoadingIndicator::new().color(color).modifier(modifier).show(ui);
                    } else {
                        CircularProgress::indeterminate()
                            .stroke(Stroke::round(STROKE.width))
                            .color(color)
                            .modifier(modifier.square(SPINNER_SIZE))
                            .show(ui);
                    }
                });
            });
        });
    }
}

fn arrow(ui: &mut Ui<'_>, shown: Anim<f32>, color: Val<Color>, modifier: Modifier) {
    let fade = ui.theme().motion.default_effects;
    let strength = move || if shown.get() >= 1.0 { 1.0 } else { WEAK };
    let opacity = ui.anim(untracked(strength));
    ui.watch(move || opacity.animate_to(strength(), fade));
    let modifier = modifier.square(SPINNER_SIZE).semantics(progress::semantics(shown.into(), None));
    ui.canvas(modifier, move |c| {
        let shown = shown.get();
        let size = ((shown.min(1.0) - ARC_START) / (1.0 - ARC_START)).max(0.0);
        if size == 0.0 {
            return;
        }
        let start = (0.4 * size - 0.25 + tension(shown)) / 2.0 * TAU;
        let sweep = MAX_ARC * size * TAU;
        let center = c.center();
        let end = Affine::rotate(start + sweep - ARROW_LAG).around(center);
        let corner = |x: f32, y: f32| {
            end.apply(center + Point::new(ARC_RADIUS + x * size, y * size - STROKE.width))
        };
        let path = Path::build(|path| {
            path.arc(center, ARC_RADIUS, start, sweep);
            path.move_to(corner(-ARROW_SIZE, 0.0));
            path.line_to(corner(0.0, ARROW_SIZE));
            path.line_to(corner(ARROW_SIZE, 0.0));
        });
        c.stroke_path(&path, &STROKE, &color.get().fade(opacity.get()).into());
    });
}

struct Pull {
    shown: Anim<f32>,
    distance: Cell<f32>,
    threshold: Cell<f32>,
    on_refresh: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Pull {
    fn pulled(&self) -> f32 {
        self.distance.get() * RESISTANCE / self.threshold.get()
    }

    fn follow(&self, axis: Axis, delta: f32, source: ScrollSource) -> f32 {
        let busy = self.on_refresh.borrow().is_none() || self.shown.is_running();
        if axis != Axis::Vertical || source != ScrollSource::User || busy {
            return 0.0;
        }
        let from = self.distance.get();
        let to = (from - delta).max(0.0);
        if to != from {
            self.distance.set(to);
            let pulled = self.pulled();
            self.shown.snap_to(pulled.min(1.0) + tension(pulled));
        }
        from - to
    }
}

fn tension(pulled: f32) -> f32 {
    let beyond = (pulled - 1.0).clamp(0.0, 2.0);
    beyond - beyond * beyond / 4.0
}

impl NestedScroll for Pull {
    fn pre_scroll(&self, axis: Axis, delta: f32, source: ScrollSource) -> f32 {
        if delta > 0.0 { self.follow(axis, delta, source) } else { 0.0 }
    }

    fn post_scroll(&self, axis: Axis, _: f32, left: f32, source: ScrollSource) -> f32 {
        self.follow(axis, left, source)
    }

    fn pre_fling(&self, axis: Axis, velocity: f32) -> f32 {
        if axis != Axis::Vertical || self.distance.get() == 0.0 {
            return 0.0;
        }
        let far_enough = self.pulled() > 1.0;
        self.distance.set(0.0);
        self.shown.animate_to(0.0, Motion::DEFAULT);
        let on_refresh = self.on_refresh.borrow().clone();
        if let Some(on_refresh) = on_refresh.filter(|_| far_enough) {
            on_refresh();
        }
        velocity.min(0.0)
    }
}
