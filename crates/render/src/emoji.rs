use skrifa::bitmap::{BitmapData, BitmapGlyph, BitmapStrikes, Origin};
use skrifa::color::{
    Brush, ColorGlyphCollection, ColorPainter, ColorPalettes, ColorStop, CompositeMode, Extend,
    Transform,
};
use skrifa::instance::{LocationRef, NormalizedCoord, Size as FontSize};
use skrifa::metrics::BoundingBox;
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::color::Color;
use crate::geom::{Affine, Point, Rect};
use crate::image::Image;
use crate::mask::{Pen, TOLERANCE};
use crate::path::{Path, PathBuilder, flatten};
use crate::raster::{Mask, Rasterizer};

const LARGEST: f32 = 512.0;
const TEXT_COLOR: u16 = 0xffff;

type Pixel = [f32; 4];

#[derive(Clone)]
pub(crate) struct Picture {
    pub image: Image,
    pub bounds: Rect,
    pub text_color: Option<Color>,
}

pub(crate) fn is_colored(font: &FontRef<'_>) -> bool {
    font.colr().is_ok() || font.cbdt().is_ok() || font.sbix().is_ok()
}

pub(crate) fn picture(
    font: &FontRef<'_>,
    coords: &[NormalizedCoord],
    glyph: u32,
    size: f32,
    text_color: Color,
) -> Option<Picture> {
    let glyph = GlyphId::new(glyph);
    let size = size.clamp(1.0, LARGEST);
    painted(font, LocationRef::new(coords), glyph, size, text_color).or_else(|| {
        let picture = BitmapStrikes::new(font).glyph_for_size(FontSize::new(size), glyph)?;
        stored(font, &picture, size)
    })
}

fn stored(font: &FontRef<'_>, glyph: &BitmapGlyph<'_>, size: f32) -> Option<Picture> {
    let image = match glyph.data {
        #[cfg(feature = "formats")]
        BitmapData::Png(file) => Image::decode(file).ok()?,
        BitmapData::Bgra(pixels) => {
            let swap = |&[b, g, r, a]: &[u8; 4]| [r, g, b, a];
            let pixels = pixels.as_chunks().0.iter().flat_map(swap).collect();
            Image::from_premultiplied(glyph.width, glyph.height, pixels)?
        }
        _ => return None,
    };
    let units = f32::from(font.head().ok()?.units_per_em());
    let (width, height) = (image.size().width / glyph.ppem_x, image.size().height / glyph.ppem_y);
    let x = glyph.bearing_x / units + glyph.inner_bearing_x / glyph.ppem_x;
    let y = -glyph.bearing_y / units - glyph.inner_bearing_y / glyph.ppem_y;
    let top = if glyph.placement_origin == Origin::TopLeft { y } else { y - height };
    Some(Picture {
        image: image.shrink((width.max(height) * size).ceil() as u32),
        bounds: Rect::new(x, top, x + width, top + height),
        text_color: None,
    })
}

fn painted(
    font: &FontRef<'_>,
    location: LocationRef<'_>,
    glyph: GlyphId,
    size: f32,
    text_color: Color,
) -> Option<Picture> {
    let glyph = ColorGlyphCollection::new(font).get(glyph)?;
    let scale = size / f32::from(font.head().ok()?.units_per_em());
    let mut canvas = Canvas::new(Affine::scale(scale, -scale));
    canvas.font = Some((font.clone(), location));
    canvas.text_color = text_color;
    if let Some(palette) = ColorPalettes::new(font).get(0) {
        let colors = palette.colors().iter();
        let channels = colors.map(|c| [c.red(), c.green(), c.blue(), c.alpha()]);
        let color = |[r, g, b, a]: [u8; 4]| Color::argb(u32::from_be_bytes([a, r, g, b]));
        canvas.palette = channels.map(color).collect();
    }
    let bounds = match glyph.bounding_box(location, FontSize::new(size)) {
        Some(b) => Rect::new(b.x_min, -b.y_max, b.x_max, -b.y_min),
        None => {
            glyph.paint(location, &mut canvas).ok()?;
            canvas.extent
        }
    };
    let bounds =
        Rect::new(bounds.x0.floor(), bounds.y0.floor(), bounds.x1.ceil(), bounds.y1.ceil());
    let most = 4.0 * size;
    let bounds = bounds.intersect(&Rect::new(-most, -most, most, most));
    if bounds.is_empty() {
        return None;
    }
    canvas.start(bounds);
    glyph.paint(location, &mut canvas).ok()?;
    let (width, height) = (bounds.width() as u32, bounds.height() as u32);
    Some(Picture {
        image: Image::from_premultiplied(width, height, canvas.finish())?,
        bounds: Affine::scale(1.0 / size, 1.0 / size).map_rect(&bounds),
        text_color: canvas.uses_text_color.then_some(text_color),
    })
}

struct Canvas<'a> {
    font: Option<(FontRef<'a>, LocationRef<'a>)>,
    palette: Vec<Color>,
    text_color: Color,
    uses_text_color: bool,
    bounds: Rect,
    extent: Rect,
    transforms: Vec<Affine>,
    clips: Vec<Option<Vec<f32>>>,
    layers: Vec<Vec<Pixel>>,
    raster: Rasterizer,
}

impl<'a> Canvas<'a> {
    fn new(transform: Affine) -> Self {
        Self {
            font: None,
            palette: Vec::new(),
            text_color: Color::BLACK,
            uses_text_color: false,
            bounds: Rect::default(),
            extent: Rect::default(),
            transforms: vec![transform],
            clips: Vec::new(),
            layers: vec![Vec::new()],
            raster: Rasterizer::default(),
        }
    }

    fn start(&mut self, bounds: Rect) {
        self.bounds = bounds;
        self.transforms.truncate(1);
        self.clips.clear();
        self.layers = vec![self.blank()];
    }

    fn blank(&self) -> Vec<Pixel> {
        vec![[0.0; 4]; (self.bounds.width() * self.bounds.height()) as usize]
    }

    fn finish(&mut self) -> Vec<u8> {
        let pixels = self.layers.swap_remove(0);
        pixels.as_flattened().iter().map(|v| (v * 255.0 + 0.5) as u8).collect()
    }

    fn transform(&self) -> Affine {
        *self.transforms.last().expect("the first one stays")
    }

    fn clip(&mut self, path: &Path) {
        let bounds = path.bounds();
        self.extent = if self.extent.is_empty() { bounds } else { self.extent.union(&bounds) };
        self.raster.begin();
        for contour in flatten(path, &Affine::IDENTITY, TOLERANCE) {
            self.raster.polygon(&contour.points);
        }
        let mask = self.raster.finish(Some(self.bounds));
        let mut clip = self.spread(&mask);
        if let Some(Some(outer)) = self.clips.last() {
            clip.iter_mut().zip(outer).for_each(|(inner, outer)| *inner *= outer);
        }
        self.clips.push(Some(clip));
    }

    fn spread(&self, mask: &Mask) -> Vec<f32> {
        let width = self.bounds.width() as i32;
        let mut all = vec![0.0; (self.bounds.width() * self.bounds.height()) as usize];
        let origin = (mask.origin.0 - self.bounds.x0 as i32, mask.origin.1 - self.bounds.y0 as i32);
        for tile in &mask.tiles {
            for row in 0..i32::from(tile.h) {
                let start = (origin.1 + i32::from(tile.y) + row) * width;
                let start = (start + origin.0 + i32::from(tile.x)) as usize;
                for (column, out) in all[start..][..usize::from(tile.w)].iter_mut().enumerate() {
                    let at = row as usize * usize::from(tile.w) + column;
                    *out = match tile.is_solid() {
                        true => 1.0,
                        false => f32::from(mask.coverage[tile.data as usize + at]) / 255.0,
                    };
                }
            }
        }
        all
    }

    fn color(&mut self, index: u16, alpha: f32) -> Pixel {
        let color = if index == TEXT_COLOR {
            self.uses_text_color = true;
            self.text_color
        } else {
            self.palette.get(usize::from(index)).copied().unwrap_or(Color::BLACK)
        };
        let a = color.a * alpha.clamp(0.0, 1.0);
        [color.r * a, color.g * a, color.b * a, a]
    }

    fn colors(&mut self, stops: &[ColorStop]) -> Vec<(f32, Pixel)> {
        stops.iter().map(|s| (s.offset, self.color(s.palette_index, s.alpha))).collect()
    }
}

impl ColorPainter for Canvas<'_> {
    fn push_transform(&mut self, t: Transform) {
        let new = self.transform() * Affine::new(t.xx, t.yx, t.xy, t.yy, t.dx, t.dy);
        self.transforms.push(new);
    }

    fn pop_transform(&mut self) {
        self.transforms.pop();
    }

    fn push_clip_glyph(&mut self, glyph: GlyphId) {
        let mut pen = Pen::new(self.transform());
        if let Some((font, location)) = &self.font
            && let Some(outline) = font.outline_glyphs().get(glyph)
        {
            _ = outline.draw((FontSize::unscaled(), *location), &mut pen);
        }
        self.clip(&pen.finish());
    }

    fn push_clip_box(&mut self, clip: BoundingBox) {
        let mut path = PathBuilder::default();
        let corners = [
            (clip.x_min, clip.y_min),
            (clip.x_max, clip.y_min),
            (clip.x_max, clip.y_max),
            (clip.x_min, clip.y_max),
        ];
        for (i, (x, y)) in corners.into_iter().enumerate() {
            let p = self.transform().apply(Point::new(x, y));
            if i == 0 {
                path.move_to(p)
            } else {
                path.line_to(p)
            };
        }
        path.close();
        self.clip(&path.finish());
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        let shade = Shade::new(self, &brush);
        let Some(back) = self.transform().inverse() else { return };
        let width = self.bounds.width() as usize;
        let clip = self.clips.last().and_then(Option::as_ref);
        let pixels = self.layers.last_mut().expect("the first one stays");
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let visible = clip.map_or(1.0, |clip| clip[i]);
            if visible > 0.0 {
                let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
                let at = back.apply(Point::new(self.bounds.x0 + x, self.bounds.y0 + y));
                let color = shade.at(at).map(|v| v * visible);
                *pixel = blend(CompositeMode::SrcOver, color, *pixel);
            }
        }
    }

    fn push_layer(&mut self, _: CompositeMode) {
        self.clips.push(None);
        self.layers.push(self.blank());
    }

    fn pop_layer_with_mode(&mut self, mode: CompositeMode) {
        self.clips.pop();
        let Some(layer) = self.layers.pop() else { return };
        let clip = self.clips.last().and_then(Option::as_ref);
        let Some(below) = self.layers.last_mut() else { return };
        for (i, (pixel, source)) in below.iter_mut().zip(layer).enumerate() {
            let visible = clip.map_or(1.0, |clip| clip[i]);
            let (old, new) = (*pixel, blend(mode, source, *pixel));
            *pixel = std::array::from_fn(|i| old[i] + (new[i] - old[i]) * visible);
        }
    }
}

enum Shade {
    Solid(Pixel),
    Linear { start: Point, across: Point, line: Line },
    Radial { start: Point, across: Point, radius: f32, growth: f32, line: Line },
    Sweep { center: Point, start: f32, turn: f32, line: Line },
}

struct Line {
    stops: Vec<(f32, Pixel)>,
    extend: Extend,
}

impl Shade {
    fn new(canvas: &mut Canvas<'_>, brush: &Brush<'_>) -> Self {
        let point = |p: &skrifa::raw::types::Point<f32>| Point::new(p.x, p.y);
        let mut line =
            |stops, extend: &Extend| Line { stops: canvas.colors(stops), extend: *extend };
        match brush {
            Brush::Solid { palette_index, alpha } => {
                Self::Solid(canvas.color(*palette_index, *alpha))
            }
            Brush::LinearGradient { p0, p1, color_stops, extend } => {
                let across = point(p1) - point(p0);
                let across = across * (1.0 / across.dot(across).max(1e-12));
                Self::Linear { start: point(p0), across, line: line(color_stops, extend) }
            }
            Brush::RadialGradient { c0, r0, c1, r1, color_stops, extend } => Self::Radial {
                start: point(c0),
                across: point(c1) - point(c0),
                radius: *r0,
                growth: r1 - r0,
                line: line(color_stops, extend),
            },
            Brush::SweepGradient { c0, start_angle, end_angle, color_stops, extend } => {
                Self::Sweep {
                    center: point(c0),
                    start: *start_angle,
                    turn: end_angle - start_angle,
                    line: line(color_stops, extend),
                }
            }
        }
    }

    fn at(&self, p: Point) -> Pixel {
        match self {
            Self::Solid(color) => *color,
            Self::Linear { start, across, line } => line.at((p - *start).dot(*across)),
            Self::Radial { start, across, radius, growth, line } => {
                let p = p - *start;
                let a = across.dot(*across) - growth * growth;
                let b = p.dot(*across) + radius * growth;
                let c = p.dot(p) - radius * radius;
                let places = if a.abs() < 1e-6 {
                    [c / (2.0 * b); 2]
                } else {
                    let root = (b * b - a * c).sqrt();
                    let (one, other) = ((b + root) / a, (b - root) / a);
                    [one.max(other), one.min(other)]
                };
                let place = places.into_iter().find(|t| radius + t * growth >= 0.0);
                place.map_or([0.0; 4], |t| line.at(t))
            }
            Self::Sweep { center, start, turn, line } => {
                let p = p - *center;
                let angle = (-p.y).atan2(p.x).to_degrees().rem_euclid(360.0);
                line.at((angle - start) / if *turn == 0.0 { 1e-6 } else { *turn })
            }
        }
    }
}

impl Line {
    fn at(&self, t: f32) -> Pixel {
        let t = match self.extend {
            Extend::Repeat => t.rem_euclid(1.0),
            Extend::Reflect => 1.0 - (t.rem_euclid(2.0) - 1.0).abs(),
            _ => t,
        };
        let next = self.stops.partition_point(|&(offset, _)| offset <= t);
        match (next.checked_sub(1).map(|i| self.stops[i]), self.stops.get(next)) {
            (Some((a, from)), Some(&(b, to))) => {
                let t = (t - a) / (b - a).max(1e-6);
                std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
            }
            (Some((_, color)), None) | (None, Some(&(_, color))) => color,
            (None, None) => [0.0; 4],
        }
    }
}

fn blend(mode: CompositeMode, source: Pixel, below: Pixel) -> Pixel {
    use CompositeMode as Mode;
    let (sa, da) = (source[3], below[3]);
    let porter_duff =
        |a: f32, b: f32| std::array::from_fn(|i| (source[i] * a + below[i] * b).clamp(0.0, 1.0));
    let mix = |f: fn(f32, f32) -> f32| {
        let part = |premultiplied: f32, alpha: f32| {
            if alpha > 0.0 { (premultiplied / alpha).min(1.0) } else { 0.0 }
        };
        std::array::from_fn(|i| {
            if i == 3 {
                return sa + da - sa * da;
            }
            let (s, d) = (source[i], below[i]);
            let both = f(part(s, sa), part(d, da)).clamp(0.0, 1.0);
            s * (1.0 - da) + d * (1.0 - sa) + both * sa * da
        })
    };
    fn screen(s: f32, d: f32) -> f32 {
        s + d - s * d
    }
    fn hard_light(s: f32, d: f32) -> f32 {
        if s <= 0.5 { 2.0 * s * d } else { screen(2.0 * s - 1.0, d) }
    }
    match mode {
        Mode::Clear => [0.0; 4],
        Mode::Src => source,
        Mode::Dest => below,
        Mode::DestOver => porter_duff(1.0 - da, 1.0),
        Mode::SrcIn => porter_duff(da, 0.0),
        Mode::DestIn => porter_duff(0.0, sa),
        Mode::SrcOut => porter_duff(1.0 - da, 0.0),
        Mode::DestOut => porter_duff(0.0, 1.0 - sa),
        Mode::SrcAtop => porter_duff(da, 1.0 - sa),
        Mode::DestAtop => porter_duff(1.0 - da, sa),
        Mode::Xor => porter_duff(1.0 - da, 1.0 - sa),
        Mode::Plus => porter_duff(1.0, 1.0),
        Mode::Screen => mix(screen),
        Mode::Overlay => mix(|s, d| hard_light(d, s)),
        Mode::Darken => mix(f32::min),
        Mode::Lighten => mix(f32::max),
        Mode::ColorDodge => mix(|s, d| if d == 0.0 { 0.0 } else { d / (1.0 - s).max(1e-6) }),
        Mode::ColorBurn => mix(|s, d| if d == 1.0 { 1.0 } else { 1.0 - (1.0 - d) / s.max(1e-6) }),
        Mode::HardLight => mix(hard_light),
        Mode::SoftLight => mix(|s, d| {
            let curve = if d <= 0.25 { ((16.0 * d - 12.0) * d + 4.0) * d } else { d.sqrt() };
            let toward = if s <= 0.5 { d * (1.0 - d) } else { curve - d };
            d + (2.0 * s - 1.0) * toward
        }),
        Mode::Difference => mix(|s, d| (s - d).abs()),
        Mode::Exclusion => mix(|s, d| s + d - 2.0 * s * d),
        Mode::Multiply => mix(|s, d| s * d),
        _ => porter_duff(1.0, 1.0 - sa),
    }
}
