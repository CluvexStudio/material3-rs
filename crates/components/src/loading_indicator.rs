use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::LazyLock;

use material3_shapes::{MaterialShape, Morph, RoundedPolygon};
use material3_tokens::loading_indicator as t;
use material3_ui::{Affine, Color, Modifier, Motion, Shape, Ui, Val};

use crate::progress;
use crate::setters::setters;
use crate::shapes::morph_path;
use crate::theme::Material;

const INTERVAL: f64 = 0.65;
const MORPH: Motion = Motion::spring(0.6, 200.0);
const TURN_DURATION: f64 = 4.666;

static WAITING: LazyLock<Sequence> = LazyLock::new(|| {
    use MaterialShape::*;
    let shapes = [SoftBurst, Cookie9Sided, Pentagon, Pill, Sunny, Cookie4Sided, Oval];
    Sequence::new(&shapes.map(RoundedPolygon::from))
});

static LOADING: LazyLock<Sequence> = LazyLock::new(|| {
    let (sin, cos) = (TAU / 20.0).sin_cos();
    let circle = MaterialShape::Circle.polygon();
    let circle = circle.transformed(|x, y| (x * cos - y * sin, x * sin + y * cos));
    Sequence::new(&[circle, MaterialShape::SoftBurst.into()])
});

/// A shape that keeps changing, for waits of a few seconds.
///
/// It is 48 dp wide and high by default.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// LoadingIndicator::new().contained().label("Loading messages").show(ui);
/// # }
/// ```
#[must_use = "call `show` to add the indicator"]
#[doc(alias = "ContainedLoadingIndicator")]
pub struct LoadingIndicator {
    progress: Val<f32>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    contained: bool,
    color: Option<Val<Color>>,
    container_color: Option<Val<Color>>,
    container_shape: Option<Shape>,
    shapes: Option<Vec<RoundedPolygon>>,
}

impl Default for LoadingIndicator {
    fn default() -> Self {
        Self::determinate(f32::NAN)
    }
}

impl LoadingIndicator {
    /// Creates an indicator for a process whose progress is unknown.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an indicator for a progress from 0.0 to 1.0. Other values are clamped, and NaN means
    /// unknown.
    pub fn determinate(progress: impl Into<Val<f32>>) -> Self {
        Self {
            progress: progress.into(),
            modifier: Modifier::new(),
            label: None,
            contained: false,
            color: None,
            container_color: None,
            container_shape: None,
            shapes: None,
        }
    }

    setters!(modifier label);

    /// Places the indicator on a round container.
    pub fn contained(mut self) -> Self {
        self.contained = true;
        self
    }

    /// Sets the color of the indicator. By default it follows from the theme.
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of the container, and turns on [`contained`](Self::contained).
    pub fn container_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.container_color = Some(color.into());
        self.contained()
    }

    /// Sets the shape of the container, and turns on [`contained`](Self::contained).
    pub fn container_shape(mut self, shape: impl Into<Shape>) -> Self {
        self.container_shape = Some(shape.into());
        self.contained()
    }

    /// Sets the shapes through which the indicator changes.
    ///
    /// # Panics
    ///
    /// [`show`](Self::show) panics if there are fewer than two shapes.
    pub fn shapes(mut self, shapes: impl IntoIterator<Item = impl Into<RoundedPolygon>>) -> Self {
        self.shapes = Some(shapes.into_iter().map(Into::into).collect());
        self
    }

    /// Adds the indicator to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let color =
            if self.contained { t::CONTAINED_ACTIVE_COLOR } else { t::ACTIVE_INDICATOR_COLOR };
        let color = self.color.unwrap_or_else(|| theme.color(color).into());
        let mut modifier = self
            .modifier
            .semantics(progress::semantics(self.progress.clone(), self.label))
            .size(t::CONTAINER_WIDTH, t::CONTAINER_HEIGHT);
        if self.contained {
            let color = self.container_color;
            let color = color.unwrap_or_else(|| theme.color(t::CONTAINED_CONTAINER_COLOR).into());
            let shape = self.container_shape;
            let shape = shape.unwrap_or_else(|| theme.corners(t::CONTAINER_SHAPE).into());
            modifier = modifier.background(color, shape);
        }

        let progress = self.progress;
        let custom = ui.memo(self.shapes, |shapes| shapes.as_deref().map(Sequence::new));
        let start = ui.memo((), |_| Cell::new(None));
        ui.canvas(modifier, move |c| {
            let side = c.size().min_side();
            if side <= 0.0 || c.is_clipped_out(&c.rect()) {
                return;
            }
            let progress = progress::known(progress.get());
            let sequence = match (&*custom, progress) {
                (Some(custom), _) => custom,
                (None, Some(_)) => &LOADING,
                (None, None) => &WAITING,
            };
            let (index, morph, turns) = match progress {
                Some(progress) => {
                    start.set(None);
                    let morphs = sequence.morphs.len() - 1;
                    let place = progress * morphs as f32;
                    let index = (place as usize).min(morphs - 1);
                    (index, place - index as f32, -progress / 2.0)
                }
                None => {
                    let now = progress::time(c).unwrap_or(0.0);
                    let time = now - start.get().unwrap_or(now);
                    start.set(Some(now - time));
                    let index = (time / INTERVAL).floor();
                    let morph = MORPH.sample(time - index * INTERVAL, 0.0, 1.0, 0.0, 0.0).value;
                    let quarters = (index % 4.0) as f32 + 1.0 + morph;
                    let turns = (time / TURN_DURATION).fract() as f32 + quarters / 4.0;
                    (index as usize % sequence.morphs.len(), morph, turns)
                }
            };
            let path = morph_path(&sequence.morphs[index], morph, Affine::IDENTITY);
            let (center, middle) = (c.center(), path.bounds().center());
            let scale = side * sequence.scale;
            c.transform(
                Affine::translate(center.x, center.y)
                    * Affine::rotate(turns * TAU)
                    * Affine::scale(scale, scale)
                    * Affine::translate(-middle.x, -middle.y),
            );
            c.fill_path(&path, &color.get().into());
        });
    }
}

struct Sequence {
    morphs: Vec<Morph>,
    scale: f32,
}

impl Sequence {
    fn new(shapes: &[RoundedPolygon]) -> Self {
        assert!(shapes.len() > 1, "a loading indicator needs at least two shapes");
        let room = shapes.iter().map(|shape| {
            let size = |[x0, y0, x1, y1]: [f32; 4]| [x1 - x0, y1 - y0];
            let shown = size(shape.calculate_bounds(true));
            let turning = size(shape.calculate_max_bounds());
            (shown[0] / turning[0]).max(shown[1] / turning[1])
        });
        let scale = t::ACTIVE_SIZE / t::CONTAINER_WIDTH * room.fold(1.0, f32::min);
        let shapes: Vec<_> = shapes.iter().map(RoundedPolygon::normalized).collect();
        let next = shapes.iter().cycle().skip(1);
        Self { morphs: shapes.iter().zip(next).map(|(a, b)| Morph::new(a, b)).collect(), scale }
    }
}
