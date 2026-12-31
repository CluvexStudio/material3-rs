use std::any::Any;
use std::cell::Cell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use material3_render::{Brush, Path, Point, Radii, Recording, Rect, Scene, Size};

use crate::modifier::{Outline, Shape};
use crate::paint;
use crate::preferences::Preferences;
use crate::state::State;
use crate::text::{Fonts, TextLayout, TextSpec};

/// The area in which a drawing function paints, with the methods of [`Scene`] and more.
///
/// Coordinates are in dp, from the top left corner of the element. Drawing outside of the element
/// is possible. When a state that the function reads changes, the element is drawn again.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>, progress: State<f32>) {
/// ui.canvas(Modifier::new().size(200.0, 8.0), move |c| {
///     let Size { width, height } = c.size();
///     c.fill_shape(&Shape::PILL, &Color::rgb(0xe8def8).into());
///     let done = Rect::new(0.0, 0.0, width * progress.get(), height);
///     c.within(done, |c| c.fill_shape(&Shape::PILL, &Color::rgb(0x6750a4).into()));
/// });
/// # }
/// ```
#[doc(alias = "DrawScope")]
pub struct Canvas<'a> {
    pub(crate) scene: &'a mut Scene,
    pub(crate) fonts: &'a mut Fonts,
    pub(crate) size: Size,
    pub(crate) rtl: bool,
    pub(crate) clock: State<f64>,
    pub(crate) redraw_at: &'a mut Option<f64>,
}

/// Keeps a drawing between frames for [`Canvas::cached`].
///
/// Create it once and move it into the drawing function.
#[derive(Default)]
pub struct Drawing(Cell<Option<Kept>>);

struct Kept {
    size: Size,
    rtl: bool,
    inputs: Box<dyn Any>,
    recording: Option<Recording>,
}

impl Canvas<'_> {
    /// Returns the size of the area in dp.
    pub fn size(&self) -> Size {
        self.size
    }

    /// Returns the bounds of the area, which begin at `(0.0, 0.0)`.
    pub fn rect(&self) -> Rect {
        self.size.to_rect()
    }

    /// Returns the middle of the area.
    pub fn center(&self) -> Point {
        self.size.center()
    }

    /// Returns whether the layout runs from right to left.
    pub fn is_rtl(&self) -> bool {
        self.rtl
    }

    /// Returns the size of a pixel in dp.
    pub fn pixel(&self) -> f32 {
        1.0 / self.scene.current_transform().mean_scale().max(1e-6)
    }

    /// Rounds a length in dp to whole pixels.
    pub fn round(&self, dp: f32) -> f32 {
        let pixel = self.pixel();
        (dp / pixel).round() * pixel
    }

    /// Rounds a length in dp up to whole pixels.
    pub fn ceil(&self, dp: f32) -> f32 {
        let pixel = self.pixel();
        (dp / pixel - 0.01).ceil() * pixel
    }

    /// Returns the time in seconds and draws the element again with every frame.
    pub fn time(&self) -> f64 {
        self.clock.get()
    }

    /// Returns the time in seconds without causing further frames.
    pub fn now(&self) -> f64 {
        self.clock.peek()
    }

    /// Returns how long an animation of the given length should take with the settings of the
    /// system.
    ///
    /// See [`Preferences::motion`].
    pub fn duration(&self, seconds: f64) -> f64 {
        seconds * f64::from(Preferences::current().motion).max(1e-6)
    }

    /// Draws the element again at a time on the clock of [`now`](Self::now).
    pub fn redraw_at(&mut self, time: f64) {
        *self.redraw_at = Some(self.redraw_at.map_or(time, |t| t.min(time)));
    }

    /// Converts a distance from the start edge to one from the left, in dp.
    pub fn start(&self, x: f32) -> f32 {
        if self.rtl { self.size.width - x } else { x }
    }

    /// Runs `f` and then undoes its changes to the transformation and the clipping.
    pub fn scoped(&mut self, f: impl FnOnce(&mut Canvas<'_>)) {
        self.scene.save();
        f(&mut Canvas {
            scene: self.scene,
            fonts: self.fonts,
            size: self.size,
            rtl: self.rtl,
            clock: self.clock,
            redraw_at: self.redraw_at,
        });
        self.scene.restore();
    }

    /// Runs `f` with a canvas that covers only `part` of this one. It does not cut anything off.
    pub fn within(&mut self, part: Rect, f: impl FnOnce(&mut Canvas<'_>)) {
        self.scoped(|c| {
            c.translate(part.x0, part.y0);
            c.size = part.size();
            f(c);
        });
    }

    /// Draws with `draw` and keeps the result in `drawing` until `inputs`, the size or the
    /// direction change.
    ///
    /// This helps with detailed drawings that rarely change. Everything that the drawing depends on
    /// has to be part of `inputs`.
    pub fn cached<D: PartialEq + 'static>(
        &mut self,
        drawing: &Drawing,
        inputs: D,
        draw: impl FnOnce(&mut Canvas<'_>),
    ) {
        let is_same = |kept: &Kept| {
            let same_inputs = kept.inputs.downcast_ref() == Some(&inputs);
            (kept.size, kept.rtl) == (self.size, self.rtl) && same_inputs
        };
        let Some(mut kept) = drawing.0.take().filter(is_same) else {
            self.scoped(draw);
            let inputs = Box::new(inputs);
            let kept = Kept { size: self.size, rtl: self.rtl, inputs, recording: None };
            return drawing.0.set(Some(kept));
        };
        if !kept.recording.as_ref().is_some_and(|recording| self.scene.replay(recording)) {
            let (pixel, (width, height)) = (self.pixel(), self.scene.size());
            let window = Size::new(width as f32 * pixel, height as f32 * pixel);
            let Some(bounds) = paint::area_to_keep(self.size, window) else {
                self.scoped(draw);
                return drawing.0.set(Some(kept));
            };
            let redraw_at = self.redraw_at.take();
            let recording = self.scene.record(Some(bounds), |scene| {
                draw(&mut Canvas {
                    scene,
                    fonts: self.fonts,
                    size: self.size,
                    rtl: self.rtl,
                    clock: self.clock,
                    redraw_at: self.redraw_at,
                });
            });
            self.scene.replay(&recording);
            let next = *self.redraw_at;
            kept.recording = next.is_none().then_some(recording);
            *self.redraw_at = next.into_iter().chain(redraw_at).reduce(f64::min);
        }
        drawing.0.set(Some(kept));
    }

    /// Cuts off everything that is drawn afterwards outside of `shape`, which has the size of the
    /// area.
    pub fn clip_shape(&mut self, shape: &Shape) {
        match shape.outline(self.size, self.rtl) {
            Outline::Rounded(radii) => self.scene.clip_rrect(self.size.to_rect(), radii),
            Outline::Path(path) => self.scene.clip_path(&path),
        }
    }

    /// Fills a shape that has the size of the area.
    pub fn fill_shape(&mut self, shape: &Shape, brush: &Brush) {
        paint::fill(self.scene, self.size, shape, self.rtl, brush);
    }

    /// Draws a line of `width` dp along the inside of a shape that has the size of the area.
    pub fn stroke_shape(&mut self, shape: &Shape, width: f32, brush: &Brush) {
        paint::stroke(self.scene, self.size, shape, self.rtl, width, brush);
    }

    /// Breaks a text into lines of at most `max_width` dp, for [`TextLayout::paint`].
    pub fn layout_text(&mut self, spec: &TextSpec, max_width: f32) -> Rc<TextLayout> {
        Rc::new(self.fonts.layout(spec, 0.0, max_width))
    }

    /// Returns the outline of a shape that has the size of the area.
    pub fn shape_path(&self, shape: &Shape) -> Path {
        match shape.outline(self.size, self.rtl) {
            Outline::Path(path) => path,
            Outline::Rounded(Radii(radii)) => Path::build(|b| {
                b.rrect(self.size.to_rect(), radii);
            }),
        }
    }
}

impl Deref for Canvas<'_> {
    type Target = Scene;

    fn deref(&self) -> &Scene {
        self.scene
    }
}

impl DerefMut for Canvas<'_> {
    fn deref_mut(&mut self) -> &mut Scene {
        self.scene
    }
}
