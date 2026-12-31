use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use linebender_resource_handle::FontData;

use crate::color::Color;
use crate::geom::{Affine, Point, Radii, Rect, Size};
use crate::image::Image;
use crate::mask::MaskCache;
use crate::path::{Path, Stroke};
use crate::ramps::Ramps;
use crate::raster::Tile;

mod recording;

pub use recording::Recording;

/// The colors of a gradient with their places from 0.0 to 1.0, in ascending order.
pub type Stops = Arc<[(f32, Color)]>;

/// What an area is filled with.
#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    /// One color.
    Solid(Color),
    /// A gradient along a line.
    Linear {
        /// Where the gradient begins.
        start: Point,
        /// Where the gradient ends.
        end: Point,
        /// The colors.
        stops: Stops,
    },
    /// A gradient from the center of a circle to its edge.
    Radial {
        /// The center of the circle.
        center: Point,
        /// The radius of the circle.
        radius: f32,
        /// The colors.
        stops: Stops,
    },
    /// A gradient around a point.
    Sweep {
        /// The point.
        center: Point,
        /// Where the gradient begins, in radians clockwise from the right.
        start_angle: f32,
        /// The colors.
        stops: Stops,
    },
    /// A picture.
    Image {
        /// The picture.
        image: Image,
        /// The part of the picture that is shown, in its pixels.
        source: Rect,
        /// Where this part is drawn.
        target: Rect,
        /// The opacity from 0.0 to 1.0.
        alpha: f32,
        /// The color that replaces those of the picture, which only keeps its transparency.
        tint: Option<Color>,
    },
}

impl From<Color> for Brush {
    fn from(color: Color) -> Self {
        Self::Solid(color)
    }
}

/// The font of some glyphs and how it is modified.
pub struct GlyphRun<'a> {
    /// The font.
    pub font: &'a FontData,
    /// The size of the font.
    pub size: f32,
    /// The position on each axis of a variable font, normalized to -16384..=16384. It may be empty.
    pub coords: &'a [i16],
    /// Whether the outlines are thickened, for a font without a bold style.
    pub embolden: bool,
    /// How far the glyphs lean to the right, in relation to their height, for a font without an
    /// italic style.
    pub skew: f32,
}

pub(crate) mod coverage {
    pub const FILL: u32 = 0;
    pub const STROKE: u32 = 1;
    pub const SHADOW: u32 = 2;
    pub const MASK: u32 = 3;
    pub const SOLID: u32 = 4;
}

pub(crate) mod paint {
    pub const SOLID: u32 = 0;
    pub const LINEAR: u32 = 1;
    pub const RADIAL: u32 = 2;
    pub const SWEEP: u32 = 3;
    pub const IMAGE: u32 = 4;
    pub const LAYER: u32 = 5;
    pub const TINTED: u32 = 6;
}

pub(crate) const HAS_CLIP: u32 = 1 << 7;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub(crate) struct Prim {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub basis: [f32; 4],
    pub radii: [f32; 4],
    pub uv: [f32; 4],
    pub paint: [f32; 4],
    pub scissor: [f32; 4],
    pub clip: [f32; 4],
    pub clip_radii: [f32; 4],
    pub color: u32,
    pub flags: u32,
    pub width: f32,
}

impl Prim {
    pub fn coverage(&self) -> u32 {
        self.flags & 0xf
    }

    pub fn paint_kind(&self) -> u32 {
        self.flags >> 4 & 0x7
    }

    pub fn ramp(&self) -> usize {
        (self.flags >> 8) as usize
    }

    pub fn is_stretched(&self) -> bool {
        let is_layer = self.flags & 0x7f == coverage::SOLID | paint::LAYER << 4;
        is_layer && self.uv[..2] != [0.0; 2]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct MaskRef {
    pub prim: u32,
    pub mask: u32,
    pub tile: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Source {
    None,
    Image(Image),
    Layer(u32),
}

#[derive(Clone, Debug)]
pub(crate) struct Draw {
    pub start: u32,
    pub end: u32,
    pub source: Source,
}

#[derive(Debug)]
pub(crate) struct Layer {
    pub bounds: [u32; 4],
    pub draws: Vec<Draw>,
}

type Rounded = (Rect, [f32; 4]);

#[derive(Clone)]
struct State {
    transform: Affine,
    alpha: f32,
    scissor: Rect,
    clip: Option<Rounded>,
    composites: Vec<Composite>,
}

#[derive(Clone)]
struct Composite {
    parent: u32,
    alpha: f32,
    mask: Option<(u32, (i32, i32))>,
    stretch: Option<(Rect, Point)>,
    scissor: Rect,
    clip: Option<Rounded>,
}

/// The drawing commands of one picture.
///
/// A scene is filled with commands between [`begin`](Self::begin) and [`finish`](Self::finish), and
/// then drawn by a renderer. It keeps the shapes of glyphs and paths, so use the same scene again
/// for the next picture.
///
/// # Examples
///
/// ```
/// use material3_render::{Brush, Color, Point, Radii, Rect, Scene, cpu};
///
/// let mut scene = Scene::new();
/// let (width, height, scale) = (200, 100, 2.0);
/// scene.begin(width, height, scale);
/// let button = Rect::new(10.0, 10.0, 90.0, 40.0);
/// scene.fill_rrect(button, Radii::FULL, &Brush::Solid(Color::rgb(0x6750a4)));
/// scene.finish();
/// let pixels = cpu::render(&scene, Color::WHITE);
/// assert_eq!(pixels.len(), 200 * 100 * 4);
/// ```
pub struct Scene {
    pub(crate) prims: Vec<Prim>,
    pub(crate) mask_refs: Vec<MaskRef>,
    pub(crate) layers: Vec<Layer>,
    pub(crate) order: Vec<u32>,
    pub(crate) masks: MaskCache,
    pub(crate) ramps: Ramps,
    id: u32,
    size: (u32, u32),
    state: State,
    stack: Vec<State>,
    target: u32,
    shift: Point,
    is_place_used: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    /// Creates an empty scene.
    pub fn new() -> Self {
        let mut scene = Self {
            prims: Vec::new(),
            mask_refs: Vec::new(),
            layers: Vec::new(),
            order: Vec::new(),
            masks: MaskCache::default(),
            ramps: Ramps::default(),
            id: Self::next_id(),
            size: (0, 0),
            state: State {
                transform: Affine::IDENTITY,
                alpha: 1.0,
                scissor: Rect::ZERO,
                clip: None,
                composites: Vec::new(),
            },
            stack: Vec::new(),
            target: 0,
            shift: Point::ZERO,
            is_place_used: false,
        };
        scene.begin(1, 1, 1.0);
        scene
    }

    /// Starts a new picture of `width` by `height` pixels. One unit of all commands is `scale`
    /// pixels long.
    pub fn begin(&mut self, width: u32, height: u32, scale: f32) {
        self.masks.begin_frame();
        self.prims.clear();
        self.mask_refs.clear();
        self.layers.clear();
        self.order.clear();
        self.ramps.begin_frame();
        self.stack.clear();
        self.size = (width, height);
        self.target = 0;
        self.shift = Point::ZERO;
        self.layers.push(Layer { bounds: [0, 0, width, height], draws: Vec::new() });
        self.state = State {
            transform: Affine::scale(scale, scale),
            alpha: 1.0,
            scissor: Rect::new(0.0, 0.0, width as f32, height as f32),
            clip: None,
            composites: Vec::new(),
        };
    }

    /// Ends the picture.
    ///
    /// # Panics
    ///
    /// Panics if [`save`](Self::save) was called more often than [`restore`](Self::restore).
    pub fn finish(&mut self) {
        assert!(
            self.stack.is_empty() && self.state.composites.is_empty(),
            "unbalanced save/restore"
        );
        if self.order.last() != Some(&0) {
            self.order.push(0);
        }
    }

    /// Returns the width and height of the picture in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Returns the number of quads that the picture consists of.
    pub fn len(&self) -> usize {
        self.prims.len()
    }

    /// Returns whether nothing was drawn.
    pub fn is_empty(&self) -> bool {
        self.prims.is_empty()
    }

    /// Remembers the transformation, the clips and the opacity until [`restore`](Self::restore).
    pub fn save(&mut self) {
        let inner = State { composites: Vec::new(), ..self.state.clone() };
        self.stack.push(std::mem::replace(&mut self.state, inner));
    }

    /// Returns to the state of the last [`save`](Self::save), and ends the layers since then.
    ///
    /// # Panics
    ///
    /// Panics if there is no saved state.
    pub fn restore(&mut self) {
        let outer = self.stack.pop().expect("restore without save");
        let inner = std::mem::replace(&mut self.state, outer);
        for composite in inner.composites.into_iter().rev() {
            self.composite(composite);
        }
    }

    /// Applies `m` to the coordinates of everything that follows.
    pub fn transform(&mut self, m: Affine) {
        self.state.transform = self.state.transform * m;
    }

    /// Moves everything that follows.
    pub fn translate(&mut self, x: f32, y: f32) {
        let t = &mut self.state.transform;
        (t.e, t.f) = (t.a * x + t.c * y + t.e, t.b * x + t.d * y + t.f);
    }

    /// Returns the transformation from the current coordinates to pixels.
    pub fn current_transform(&self) -> Affine {
        self.state.transform
    }

    /// Returns where `p` is in the window, in pixels.
    ///
    /// A [`Recording`] in which this was called is only valid at the same place.
    pub fn place_in_window(&mut self, p: Point) -> Point {
        self.is_place_used = true;
        self.state.transform.apply(p) + self.shift
    }

    /// Replaces the transformation from coordinates to pixels.
    pub fn set_transform(&mut self, m: Affine) {
        self.state.transform = m;
    }

    /// Multiplies the opacity of everything that follows by `alpha`.
    ///
    /// Where things overlap, they shine through. Use [`layer`](Self::layer) to fade them as a
    /// whole.
    pub fn fade(&mut self, alpha: f32) {
        self.state.alpha *= alpha.clamp(0.0, 1.0);
    }

    /// Returns whether nothing of `rect` is visible.
    pub fn is_clipped_out(&self, rect: &Rect) -> bool {
        !self.state.transform.map_rect(rect).intersects(&self.state.scissor)
    }

    /// Limits everything that follows to `rect`.
    pub fn clip_rect(&mut self, rect: Rect) {
        self.clip_rrect(rect, Radii::ZERO);
    }

    /// Limits everything that follows to a rounded rectangle.
    pub fn clip_rrect(&mut self, rect: Rect, radii: Radii) {
        if !self.state.transform.is_axis_aligned() {
            let radii = radii.resolve(rect.size());
            self.clip_path(&Path::build(|b| {
                b.rrect(rect, radii);
            }));
            return;
        }
        let device = self.state.transform.map_rect(&rect);
        let scale = self.state.transform.mean_scale();
        let radii = radii.resolve(rect.size()).map(|r| r * scale);
        if radii.iter().all(|&r| r < 0.5) {
            let [x0, y0, x1, y1] = device.to_array().map(round);
            self.state.scissor = self.state.scissor.intersect(&Rect::new(x0, y0, x1, y1));
            return;
        }
        let (scissor, clip) = (self.state.scissor, (device, radii));
        if is_within(&(scissor, [0.0; 4]), &clip) {
            return;
        }
        if let Some(outer) = self.state.clip {
            if is_within(&outer, &clip) {
                return;
            }
            let seen = (scissor.intersect(&device), [0.0; 4]);
            if !is_within(&clip, &outer) && !is_within(&seen, &outer) {
                self.push_layer(device, 1.0, None);
            }
        }
        self.state.scissor = self.state.scissor.intersect(&Rect::new(
            device.x0.floor(),
            device.y0.floor(),
            device.x1.ceil(),
            device.y1.ceil(),
        ));
        self.state.clip = Some(clip);
    }

    /// Limits everything that follows to the inside of `path`.
    pub fn clip_path(&mut self, path: &Path) {
        let bounds = self.state.transform.map_rect(&path.bounds());
        let (mask, at) = self.masks.path(path, None, &self.state.transform, &self.state.scissor);
        self.push_layer(bounds.expand(1.0), 1.0, Some((mask, at)));
    }

    /// Draws everything until [`restore`](Self::restore) as one picture with the opacity `alpha`.
    ///
    /// `bounds` has to contain all of it. With an `alpha` of 1.0, this has no effect.
    pub fn layer(&mut self, bounds: Rect, alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        if alpha < 1.0 {
            let bounds = self.state.transform.map_rect(&bounds);
            self.push_layer(bounds, alpha, None);
        }
    }

    /// Stretches everything until [`restore`](Self::restore), like a list that is pulled beyond its
    /// end.
    ///
    /// `by` is in relation to the size of `area`. Positive values stretch to the right and down,
    /// negative ones to the left and up. The opposite edge of `area` stays in its place. While the
    /// coordinates are rotated, this has no effect.
    pub fn stretch(&mut self, area: Rect, by: Point) {
        let transform = self.state.transform;
        if by == Point::ZERO || area.is_empty() || !transform.is_axis_aligned() {
            return;
        }
        let area = transform.map_rect(&area);
        let mut bounds = self.state.scissor;
        if by.x != 0.0 {
            (bounds.x0, bounds.x1) = (area.x0, area.x1);
        }
        if by.y != 0.0 {
            (bounds.y0, bounds.y1) = (area.y0, area.y1);
        }
        self.push_layer(bounds, 1.0, None);
        if let Some(composite) = self.state.composites.last_mut() {
            composite.stretch = Some((area, by));
        }
    }

    fn push_layer(&mut self, bounds: Rect, alpha: f32, mask: Option<(u32, (i32, i32))>) {
        let bounds = self.state.scissor.intersect(&bounds);
        let pixels = layer_bounds(&bounds);
        let [x, y, w, h] = pixels.map(|v| v as f32);
        let index = self.layers.len() as u32;
        self.layers.push(Layer { bounds: pixels, draws: Vec::new() });
        let state = &mut self.state;
        state.composites.push(Composite {
            parent: self.target,
            alpha: alpha * state.alpha,
            mask,
            stretch: None,
            scissor: state.scissor,
            clip: state.clip.take(),
        });
        state.alpha = 1.0;
        state.scissor = if bounds.is_empty() { Rect::ZERO } else { Rect::new(x, y, x + w, y + h) };
        self.target = index;
    }

    fn composite(&mut self, composite: Composite) {
        let layer = self.target;
        self.target = composite.parent;
        if self.layers[layer as usize].draws.is_empty() {
            return;
        }
        self.order.push(layer);
        let [x, y, w, h] = self.layers[layer as usize].bounds.map(|v| v as f32);
        let mut base = prim(&composite.scissor, &composite.clip);
        base.color = Color::WHITE.with_alpha(composite.alpha).to_rgba8();
        base.flags |= coverage::SOLID | paint::LAYER << 4;
        if let Some((area, by)) = composite.stretch {
            base.radii = [area.x0, area.y0, area.width(), area.height()];
            base.uv = [by.x, by.y, 0.0, 0.0];
        }
        match composite.mask {
            None => {
                let paint = [0.0, 0.0, w, h];
                let quad = quad(Prim { paint, ..base }, &Rect::new(x, y, x + w, y + h));
                self.push(quad, Source::Layer(layer));
            }
            Some((mask, at)) => {
                self.push_mask(mask, at, base, |t| {
                    ([t.x0 - x, t.y0 - y, t.x1 - x, t.y1 - y], Source::Layer(layer))
                });
            }
        }
    }

    fn base_prim(&self) -> Prim {
        prim(&self.state.scissor, &self.state.clip)
    }

    /// Fills a rectangle.
    pub fn fill_rect(&mut self, rect: Rect, brush: &Brush) {
        self.fill_rrect(rect, Radii::ZERO, brush);
    }

    /// Fills a rounded rectangle.
    pub fn fill_rrect(&mut self, rect: Rect, radii: Radii, brush: &Brush) {
        self.rrect(rect, radii, coverage::FILL, 0.0, brush);
    }

    /// Draws the border of a rounded rectangle. It lies inside of `rect` and is `width` thick.
    pub fn stroke_rrect(&mut self, rect: Rect, radii: Radii, width: f32, brush: &Brush) {
        let width = width * self.state.transform.mean_scale();
        if width > 0.0 {
            self.rrect(rect, radii, coverage::STROKE, width, brush);
        }
    }

    /// Fills a rounded rectangle that fades out towards its edge within the distance `blur`.
    pub fn shadow(&mut self, rect: Rect, radii: Radii, blur: f32, color: Color) {
        let blur = (blur * self.state.transform.mean_scale()).max(0.01);
        self.rrect(rect, radii, coverage::SHADOW, blur, &Brush::Solid(color));
    }

    fn rrect(&mut self, rect: Rect, radii: Radii, kind: u32, width: f32, brush: &Brush) {
        if rect.is_empty() {
            return;
        }
        let m = self.state.transform;
        let device = m.map_rect(&rect);
        if !device.expand(1.0).intersects(&self.state.scissor) {
            return;
        }
        let radii = radii.resolve(rect.size());
        let mut prim = self.base_prim();
        prim.width = width;
        if m.is_axis_aligned() && m.a == m.d {
            prim.radii = radii.map(|r| r * m.a);
            prim = quad(prim, &device);
        } else {
            let sx = m.a.hypot(m.b).max(1e-6);
            let sy = m.c.hypot(m.d).max(1e-6);
            let center = m.apply(rect.center());
            prim.center = [center.x, center.y];
            prim.half = [rect.width() * 0.5 * sx, rect.height() * 0.5 * sy];
            prim.basis = [m.a / sx, m.b / sx, m.c / sy, m.d / sy];
            prim.radii = radii.map(|r| r * sx.min(sy));
        }
        prim.flags |= kind;
        let source = match brush {
            Brush::Image { image, source, target, alpha, tint } => {
                prim.paint = part_of(image, source, target, &rect);
                self.set_tint(&mut prim, *alpha, *tint);
                Source::Image(image.clone())
            }
            _ => {
                self.set_paint(&mut prim, brush);
                Source::None
            }
        };
        if prim.color >> 24 != 0 {
            self.push(prim, source);
        }
    }

    fn set_tint(&self, prim: &mut Prim, alpha: f32, tint: Option<Color>) {
        let kind = if tint.is_some() { paint::TINTED } else { paint::IMAGE };
        prim.color = tint.unwrap_or(Color::WHITE).fade(alpha * self.state.alpha).to_rgba8();
        prim.flags |= kind << 4;
    }

    fn set_paint(&mut self, prim: &mut Prim, brush: &Brush) {
        let m = self.state.transform;
        let alpha = self.state.alpha;
        let (kind, stops) = match brush {
            Brush::Solid(color) => {
                prim.color = color.fade(alpha).to_rgba8();
                return;
            }
            Brush::Linear { start, end, stops } => {
                let (p, q) = (m.apply(*start), m.apply(*end));
                let d = q - p;
                let k = 1.0 / d.dot(d).max(1e-12);
                prim.paint = [p.x, p.y, d.x * k, d.y * k];
                (paint::LINEAR, stops)
            }
            Brush::Radial { center, radius, stops } => {
                let c = m.apply(*center);
                prim.paint = [c.x, c.y, 1.0 / (radius * m.mean_scale()).max(1e-6), 0.0];
                (paint::RADIAL, stops)
            }
            Brush::Sweep { center, start_angle, stops } => {
                let c = m.apply(*center);
                prim.paint = [c.x, c.y, start_angle + m.b.atan2(m.a), 0.0];
                (paint::SWEEP, stops)
            }
            Brush::Image { .. } => unreachable!("handled by the callers"),
        };
        prim.color = Color::WHITE.with_alpha(alpha).to_rgba8();
        prim.flags |= kind << 4 | (self.ramps.find(stops) as u32) << 8;
    }

    /// Fills the inside of a path. Areas that the path surrounds in opposite directions stay empty.
    pub fn fill_path(&mut self, path: &Path, brush: &Brush) {
        self.path(path, None, brush);
    }

    /// Draws the line of a path.
    pub fn stroke_path(&mut self, path: &Path, stroke: &Stroke, brush: &Brush) {
        if stroke.width > 0.0 {
            self.path(path, Some(stroke), brush);
        }
    }

    fn path(&mut self, path: &Path, stroke: Option<&Stroke>, brush: &Brush) {
        let m = self.state.transform;
        let reach = stroke.map_or(0.0, |s| s.width * 2.0);
        if path.is_empty()
            || !m.map_rect(&path.bounds().expand(reach)).expand(1.0).intersects(&self.state.scissor)
        {
            return;
        }
        if let Brush::Image { image, source, target, alpha, tint } = brush {
            if !m.is_axis_aligned() {
                self.save();
                self.clip_path(path);
                self.fill_rect(*target, brush);
                self.restore();
                return;
            }
            let (mask, at) = self.masks.path(path, stroke, &m, &self.state.scissor);
            let device = m.map_rect(target);
            let mut base = self.base_prim();
            self.set_tint(&mut base, *alpha, *tint);
            self.push_mask(mask, at, base, |t| {
                (part_of(image, source, &device, t), Source::Image(image.clone()))
            });
            return;
        }
        let mut base = self.base_prim();
        self.set_paint(&mut base, brush);
        if base.color >> 24 == 0 {
            return;
        }
        let (mask, at) = self.masks.path(path, stroke, &m, &self.state.scissor);
        let paint = base.paint;
        self.push_mask(mask, at, base, |_| (paint, Source::None));
    }

    /// Draws glyphs, each with its number in the font and the start of its baseline.
    ///
    /// Emoji keep their own colors. A [`Brush::Image`] counts as black.
    pub fn glyphs(
        &mut self,
        run: &GlyphRun<'_>,
        glyphs: impl IntoIterator<Item = (u32, f32, f32)>,
        brush: &Brush,
    ) {
        let m = self.state.transform;
        let mut base = self.base_prim();
        match brush {
            Brush::Image { .. } => self.set_paint(&mut base, &Brush::Solid(Color::BLACK)),
            _ => self.set_paint(&mut base, brush),
        }
        if base.color >> 24 == 0 {
            return;
        }
        let shear = Affine::new(1.0, 0.0, -run.skew, 1.0, 0.0, 0.0);
        let instance =
            self.masks.instance(run.font, run.size, run.coords, run.embolden, &(m * shear));
        let reach = run.size * m.mean_scale() * 2.0;
        let visible = self.state.scissor.expand(reach);
        let upright = m.b == 0.0 && m.c == 0.0;
        let is_colored = self.masks.is_colored(instance);
        for (glyph, x, y) in glyphs {
            let p = m.apply(Point::new(x, y));
            if !visible.contains(p) {
                continue;
            }
            let phase = round(p.x * 4.0);
            let (px, sub) = ((phase / 4.0).floor(), phase.rem_euclid(4.0));
            let py = if upright { round(p.y) } else { (p.y + NUDGE).floor() };
            if is_colored && self.picture(instance, glyph, p, run.size, brush) {
                continue;
            }
            let mask = self.masks.glyph(instance, glyph, sub as u32);
            let paint = base.paint;
            self.push_mask(mask, (px as i32, py as i32), base, |_| (paint, Source::None));
        }
    }

    fn picture(&mut self, instance: u32, glyph: u32, at: Point, size: f32, brush: &Brush) -> bool {
        let color = if let Brush::Solid(color) = brush { *color } else { Color::BLACK };
        let text_color = color.with_alpha(1.0);
        let Some(picture) = self.masks.picture(instance, glyph, text_color) else { return false };
        let m = self.state.transform;
        let at = if m.is_axis_aligned() { Point::new(round(at.x), round(at.y)) } else { at };
        self.state.transform = Affine { e: at.x, f: at.y, ..m * Affine::scale(size, size) };
        let (image, target) = (picture.image, picture.bounds);
        let source = image.size().to_rect();
        let brush = Brush::Image { image, source, target, alpha: color.a, tint: None };
        self.fill_rect(target, &brush);
        self.state.transform = m;
        true
    }

    fn push_mask(
        &mut self,
        mask: u32,
        at: (i32, i32),
        base: Prim,
        paint: impl Fn(&Rect) -> ([f32; 4], Source),
    ) {
        let entry = &self.masks.entries[mask as usize].mask;
        let origin = ((at.0 + entry.origin.0) as f32, (at.1 + entry.origin.1) as f32);
        for index in 0..entry.tiles.len() {
            let tile: Tile = self.masks.entries[mask as usize].mask.tiles[index];
            let (x, y) = (origin.0 + tile.x as f32, origin.1 + tile.y as f32);
            let rect = Rect::new(x, y, x + tile.w as f32, y + tile.h as f32);
            let [left, top, right, bottom] = base.scissor;
            if !rect.intersects(&Rect::new(left, top, right, bottom)) {
                continue;
            }
            let mut prim = quad(base, &rect);
            let source;
            (prim.paint, source) = paint(&rect);
            prim.flags =
                prim.flags & !0xf | if tile.is_solid() { coverage::SOLID } else { coverage::MASK };
            if !tile.is_solid() {
                self.mask_refs.push(MaskRef {
                    prim: self.prims.len() as u32,
                    mask,
                    tile: index as u32,
                });
            }
            self.push(prim, source);
        }
    }

    fn push(&mut self, prim: Prim, source: Source) {
        let index = self.prims.len() as u32;
        self.prims.push(prim);
        self.append(Draw { start: index, end: index + 1, source });
    }

    fn append(&mut self, draw: Draw) {
        let draws = &mut self.layers[self.target as usize].draws;
        let none = Source::None;
        match draws.last_mut() {
            Some(last)
                if last.end == draw.start
                    && (draw.source == none
                        || last.source == none
                        || last.source == draw.source) =>
            {
                last.end = draw.end;
                if last.source == none {
                    last.source = draw.source;
                }
            }
            _ => draws.push(draw),
        }
    }
}

const NUDGE: f32 = 1.0 / 128.0;

pub(crate) fn round(v: f32) -> f32 {
    (v + NUDGE).round()
}

fn layer_bounds(bounds: &Rect) -> [u32; 4] {
    let (x, y) = (bounds.x0.floor().max(0.0), bounds.y0.floor().max(0.0));
    let (w, h) = ((bounds.x1.ceil() - x).max(1.0), (bounds.y1.ceil() - y).max(1.0));
    [x, y, w, h].map(|v| v as u32)
}

fn prim(scissor: &Rect, clip: &Option<Rounded>) -> Prim {
    let (clip, clip_radii, flags) = match clip {
        Some((rect, radii)) => (rect.to_array(), *radii, HAS_CLIP),
        None => ([0.0; 4], [0.0; 4], 0),
    };
    Prim {
        basis: [1.0, 0.0, 0.0, 1.0],
        scissor: scissor.to_array(),
        clip,
        clip_radii,
        flags,
        ..Prim::default()
    }
}

fn quad(prim: Prim, rect: &Rect) -> Prim {
    let center = rect.center();
    Prim { center: [center.x, center.y], half: [rect.width() * 0.5, rect.height() * 0.5], ..prim }
}

fn part_of(image: &Image, source: &Rect, target: &Rect, rect: &Rect) -> [f32; 4] {
    let Size { width, height } = image.size();
    let u = |x: f32| (source.x0 + (x - target.x0) / target.width() * source.width()) / width;
    let v = |y: f32| (source.y0 + (y - target.y0) / target.height() * source.height()) / height;
    [u(rect.x0), v(rect.y0), u(rect.x1), v(rect.y1)]
}

fn is_within((inner, inner_radii): &Rounded, (outer, outer_radii): &Rounded) -> bool {
    const TOLERANCE: f32 = 0.01;
    let (left, right) = (inner.x0 - outer.x0, outer.x1 - inner.x1);
    let (top, bottom) = (inner.y0 - outer.y0, outer.y1 - inner.y1);
    if left.min(right).min(top).min(bottom) < -TOLERANCE {
        return false;
    }
    let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
    corners.into_iter().zip(inner_radii.iter().zip(outer_radii)).all(|((x, y), (r, outer))| {
        let more = outer - r;
        let (x, y) = (more - x, more - y);
        x <= 0.0 || y <= 0.0 || x.hypot(y) <= more + TOLERANCE
    })
}
