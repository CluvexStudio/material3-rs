use crate::color::Color;
use crate::geom::{Rect, Size};
use crate::image::Image;
use crate::ramps::RAMP_WIDTH;
use crate::scene::{Draw, HAS_CLIP, Prim, Scene, Source, coverage, paint};

type Pixel = [f32; 4];

struct Target {
    x: u32,
    y: u32,
    w: usize,
    h: usize,
    pixels: Vec<Pixel>,
}

/// Draws `scene` on `background` without a graphics card.
///
/// Returns the pixels from left to right and from top to bottom, with 4 bytes (RGBA) for each. Call
/// [`Scene::finish`] before.
pub fn render(scene: &Scene, background: Color) -> Vec<u8> {
    let mut targets: Vec<Option<Target>> = scene.layers.iter().map(|_| None).collect();
    let masks = scene.mask_of_prims();
    for &index in &scene.order {
        let layer = &scene.layers[index as usize];
        let [x, y, w, h] = layer.bounds;
        let clear = if index == 0 {
            let c = background;
            [c.r * c.a, c.g * c.a, c.b * c.a, c.a]
        } else {
            [0.0; 4]
        };
        let (w, h) = (w as usize, h as usize);
        let mut target = Target { x, y, w, h, pixels: vec![clear; w * h] };

        let threads = std::thread::available_parallelism().map_or(1, usize::from).min(16);
        let band = h.div_ceil(threads).max(16);
        std::thread::scope(|scope| {
            for (i, rows) in target.pixels.chunks_mut(band * w.max(1)).enumerate() {
                let (targets, masks) = (&targets, &masks);
                scope.spawn(move || {
                    let origin = (x, y + (i * band) as u32);
                    for draw in &layer.draws {
                        run(scene, draw, targets, masks, origin, w, rows);
                    }
                });
            }
        });
        targets[index as usize] = Some(target);
    }
    let window = targets.swap_remove(0).expect("the window is always rendered");
    window
        .pixels
        .iter()
        .flat_map(|&[r, g, b, a]| {
            let k = if a > 0.0 { 255.0 / a } else { 0.0 };
            [r * k, g * k, b * k, a * 255.0].map(|v| (v + 0.5).clamp(0.0, 255.0) as u8)
        })
        .collect()
}

impl Scene {
    fn mask_of_prims(&self) -> Vec<Option<(&[u8], usize)>> {
        let mut masks = vec![None; self.prims.len()];
        for r in &self.mask_refs {
            let mask = &self.masks.entries[r.mask as usize].mask;
            let tile = &mask.tiles[r.tile as usize];
            masks[r.prim as usize] = Some((&mask.coverage[tile.data as usize..], tile.w as usize));
        }
        masks
    }
}

fn run(
    scene: &Scene,
    draw: &Draw,
    targets: &[Option<Target>],
    masks: &[Option<(&[u8], usize)>],
    origin: (u32, u32),
    width: usize,
    rows: &mut [Pixel],
) {
    let height = rows.len() / width;
    for index in draw.start..draw.end {
        let prim = &scene.prims[index as usize];
        let kind = prim.coverage();
        let pad = match kind {
            coverage::FILL | coverage::STROKE => 1.0,
            _ => 0.0,
        };
        let [bx, by, cx, cy] = prim.basis;
        let (hx, hy) = (prim.half[0] + pad, prim.half[1] + pad);
        let (ex, ey) = (bx.abs() * hx + cx.abs() * hy, by.abs() * hx + cy.abs() * hy);
        let [px, py] = prim.center;
        let [sx0, sy0, sx1, sy1] = prim.scissor;
        let area =
            Rect::new(px - ex, py - ey, px + ex, py + ey).intersect(&Rect::new(sx0, sy0, sx1, sy1));
        let (ox, oy) = (origin.0 as f32, origin.1 as f32);
        let x0 = (area.x0 - ox).floor().max(0.0) as usize;
        let y0 = (area.y0 - oy).floor().max(0.0) as usize;
        let x1 = ((area.x1 - ox).ceil().max(0.0) as usize).min(width);
        let y1 = ((area.y1 - oy).ceil().max(0.0) as usize).min(height);
        let det = bx * cy - by * cx;
        for row in y0..y1 {
            for column in x0..x1 {
                let device = [ox + column as f32 + 0.5, oy + row as f32 + 0.5];
                let (dx, dy) = (device[0] - px, device[1] - py);
                let p = [(dx * cy - dy * cx) / det, (dy * bx - dx * by) / det];
                if p[0].abs() > hx || p[1].abs() > hy {
                    continue;
                }
                let alpha = cover(prim, p, device, masks[index as usize]);
                if alpha <= 0.0 {
                    continue;
                }
                let color = shade(scene, prim, p, device, &draw.source, targets);
                let out = &mut rows[row * width + column];
                let keep = 1.0 - color[3] * alpha;
                for (out, c) in out.iter_mut().zip(color) {
                    *out = c * alpha + *out * keep;
                }
            }
        }
    }
}

fn cover(prim: &Prim, p: [f32; 2], device: [f32; 2], mask: Option<(&[u8], usize)>) -> f32 {
    let [sx0, sy0, sx1, sy1] = prim.scissor;
    if device[0] < sx0 || device[1] < sy0 || device[0] > sx1 || device[1] > sy1 {
        return 0.0;
    }
    let mut value = match prim.coverage() {
        coverage::FILL => rrect_coverage(p, prim.half, &prim.radii),
        coverage::STROKE => {
            let inner = prim.radii.map(|r| (r - prim.width).max(0.0));
            let half = prim.half.map(|h| (h - prim.width).max(0.0));
            rrect_coverage(p, prim.half, &prim.radii) - rrect_coverage(p, half, &inner)
        }
        coverage::SHADOW => shadow_coverage(p, prim.half, &prim.radii, prim.width),
        coverage::MASK => {
            let (bytes, stride) = mask.expect("mask quads always have a mask");
            let x = (p[0] + prim.half[0]) as usize;
            let y = (p[1] + prim.half[1]) as usize;
            bytes[y * stride + x] as f32 / 255.0
        }
        _ => 1.0,
    };
    if prim.flags & HAS_CLIP != 0 {
        let [x0, y0, x1, y1] = prim.clip;
        let half = [(x1 - x0) * 0.5, (y1 - y0) * 0.5];
        let p = [device[0] - x0 - half[0], device[1] - y0 - half[1]];
        value *= rrect_coverage(p, half, &prim.clip_radii);
    }
    value
}

fn corner(p: [f32; 2], radii: &[f32; 4]) -> f32 {
    match (p[0] > 0.0, p[1] > 0.0) {
        (false, false) => radii[0],
        (true, false) => radii[1],
        (true, true) => radii[2],
        (false, true) => radii[3],
    }
}

fn rrect_coverage(p: [f32; 2], half: [f32; 2], radii: &[f32; 4]) -> f32 {
    if corner(p, radii) == 0.0 {
        let side = |i: usize| (half[i] + 0.5 - p[i].abs()).min(half[i] * 2.0).clamp(0.0, 1.0);
        return side(0) * side(1);
    }
    (0.5 - rrect_distance(p, half, radii)).clamp(0.0, 1.0)
}

fn rrect_distance(p: [f32; 2], half: [f32; 2], radii: &[f32; 4]) -> f32 {
    let r = corner(p, radii);
    let q = [p[0].abs() - half[0] + r, p[1].abs() - half[1] + r];
    q[0].max(q[1]).min(0.0) + q[0].max(0.0).hypot(q[1].max(0.0)) - r
}

fn shadow_coverage(p: [f32; 2], half: [f32; 2], radii: &[f32; 4], blur: f32) -> f32 {
    let rest = 1.0 - (-rrect_distance(p, half, radii) / blur).clamp(0.0, 1.0);
    ((-4.0 * rest * rest).exp() - 0.018).max(0.0)
}

fn shade(
    scene: &Scene,
    prim: &Prim,
    p: [f32; 2],
    device: [f32; 2],
    source: &Source,
    targets: &[Option<Target>],
) -> Pixel {
    let [r, g, b, a] = prim.color.to_le_bytes().map(|v| v as f32 / 255.0);
    let [x0, y0, x1, y1] = prim.paint;
    let kind = prim.paint_kind();
    if kind == paint::SOLID {
        return [r * a, g * a, b * a, a];
    }
    let sampled = if matches!(kind, paint::IMAGE | paint::LAYER | paint::TINTED) {
        let u = x0 + (x1 - x0) * (p[0] / prim.half[0] * 0.5 + 0.5);
        let v = y0 + (y1 - y0) * (p[1] / prim.half[1] * 0.5 + 0.5);
        match source {
            Source::Image(image) => {
                let Size { width, height } = image.size();
                let across = (x1 - x0).abs() * width / (prim.half[0] * 2.0);
                let down = (y1 - y0).abs() * height / (prim.half[1] * 2.0);
                sample_image(image, u * width, v * height, across.min(down))
            }
            Source::Layer(layer) => {
                let layer = targets[*layer as usize].as_ref().expect("layers render in order");
                debug_assert!(layer.x <= device[0] as u32 && layer.y <= device[1] as u32);
                let texel = |x: i32, y: i32| {
                    let x = (x.max(0) as usize).min(layer.w - 1);
                    let y = (y.max(0) as usize).min(layer.h - 1);
                    layer.pixels[y * layer.w + x]
                };
                let [by_x, by_y, ..] = prim.uv;
                if prim.coverage() != coverage::SOLID || (by_x, by_y) == (0.0, 0.0) {
                    texel(u.floor() as i32, v.floor() as i32)
                } else {
                    let [left, top, width, height] = prim.radii;
                    let x = unstretch(device[0], left, width, by_x) - device[0];
                    let y = unstretch(device[1], top, height, by_y) - device[1];
                    bilinear(u + x, v + y, texel)
                }
            }
            Source::None => [0.0; 4],
        }
    } else {
        let (vx, vy) = (device[0] - x0, device[1] - y0);
        let t = match kind {
            paint::LINEAR => vx * x1 + vy * y1,
            paint::RADIAL => vx.hypot(vy) * x1,
            _ => ((vy.atan2(vx) - x1) / std::f32::consts::TAU).rem_euclid(1.0),
        };
        let x = t.clamp(0.0, 1.0) * (RAMP_WIDTH - 1) as f32;
        let row = scene.ramps.row(prim.ramp());
        let texel =
            |i: usize| std::array::from_fn(|c| row[i.min(RAMP_WIDTH - 1) * 4 + c] as f32 / 255.0);
        mix(texel(x as usize), texel(x as usize + 1), x.fract())
    };
    if kind == paint::TINTED {
        let a = a * sampled[3];
        return [r * a, g * a, b * a, a];
    }
    sampled.map(|v| v * a)
}

fn unstretch(at: f32, start: f32, extent: f32, by: f32) -> f32 {
    let part = (at - start) / extent;
    let rest = if by > 0.0 { 1.0 - part } else { part };
    let more = by.abs();
    let place = 1.0 / (1.0 + more) - rest / (1.0 + more * (0.3 + 0.7 * rest));
    start + extent * if by > 0.0 { place } else { 1.0 - place }
}

fn mix(a: Pixel, b: Pixel, t: f32) -> Pixel {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn sample_image(image: &Image, u: f32, v: f32, footprint: f32) -> Pixel {
    let ((w, h), pixels) = (image.dimensions(0), image.pixels_from(0));
    let texel = |x: i32, y: i32| -> Pixel {
        let (x, y) = (x.clamp(0, w as i32 - 1) as usize, y.clamp(0, h as i32 - 1) as usize);
        let i = (y * w as usize + x) * 4;
        std::array::from_fn(|c| pixels[i + c] as f32 / 255.0)
    };
    if footprint > 1.5 {
        let n = footprint.ceil().min(16.0) as i32;
        let start = |c: f32| c - footprint * 0.5 + footprint / n as f32 * 0.5;
        let mut sum = [0.0; 4];
        for j in 0..n {
            for i in 0..n {
                let x = start(u) + footprint / n as f32 * i as f32;
                let y = start(v) + footprint / n as f32 * j as f32;
                let t = texel(x.floor() as i32, y.floor() as i32);
                sum = std::array::from_fn(|c| sum[c] + t[c]);
            }
        }
        return sum.map(|v| v / (n * n) as f32);
    }
    bilinear(u, v, texel)
}

fn bilinear(u: f32, v: f32, texel: impl Fn(i32, i32) -> Pixel) -> Pixel {
    let (x, y) = (u - 0.5, v - 0.5);
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let top = mix(texel(xi, yi), texel(xi + 1, yi), x - x.floor());
    let bottom = mix(texel(xi, yi + 1), texel(xi + 1, yi + 1), x - x.floor());
    mix(top, bottom, y - y.floor())
}
