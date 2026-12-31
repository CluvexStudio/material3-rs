use std::sync::atomic::{AtomicU32, Ordering};

use crate::geom::{Affine, Point, Rect};

use super::{
    Draw, HAS_CLIP, Layer, MaskRef, Prim, Rounded, Scene, Source, State, is_within, layer_bounds,
    paint, quad,
};

const MOST: f32 = u16::MAX as f32;

/// Commands of a [`Scene`] that can be drawn again without computing them anew.
pub struct Recording {
    scene: u32,
    transform: Affine,
    place: Option<Point>,
    seen: Option<(Point, Rect)>,
    prims: Vec<Prim>,
    mask_refs: Vec<MaskRef>,
    masks: Vec<(u32, u32)>,
    ramps: Vec<(u32, u64)>,
    layers: Vec<Layer>,
    order: Vec<u32>,
    clips: Vec<Rounded>,
}

impl Recording {
    /// Returns the number of quads.
    pub fn len(&self) -> usize {
        self.prims.len()
    }

    /// Returns whether nothing was recorded.
    pub fn is_empty(&self) -> bool {
        self.prims.is_empty()
    }
}

impl Scene {
    /// Records what `draw` draws, without showing it. [`replay`](Self::replay) does that.
    ///
    /// `bounds` has to contain everything that is drawn. Without it, only what is visible now is
    /// recorded, and the recording is only valid at this place.
    pub fn record(&mut self, bounds: Option<Rect>, draw: impl FnOnce(&mut Self)) -> Recording {
        let (here, visible) = (self.state.transform, self.state.scissor);
        let device = bounds.map_or(visible, |bounds| here.map_rect(&bounds));
        let corner = Point::new(device.x0.floor(), device.y0.floor());
        let transform = Affine { e: here.e - corner.x, f: here.f - corner.y, ..here };
        let (width, height) = (device.x1.ceil() - corner.x, device.y1.ceil() - corner.y);
        let area = Rect::new(0.0, 0.0, width.clamp(1.0, MOST), height.clamp(1.0, MOST));
        let state =
            State { transform, alpha: 1.0, scissor: area, clip: None, composites: Vec::new() };
        let outer = std::mem::replace(&mut self.state, state);
        let (shift, was_asked) = (self.shift, std::mem::take(&mut self.is_place_used));
        self.shift = shift + corner;
        let first = self.layers.len() as u32;
        self.layers.push(Layer { bounds: layer_bounds(&area), draws: Vec::new() });
        let target = std::mem::replace(&mut self.target, first);
        let (prims, refs) = (self.prims.len(), self.mask_refs.len());
        let order = self.order.len();

        self.save();
        draw(self);
        self.restore();

        let place = self.is_place_used.then_some(self.shift);
        self.is_place_used |= was_asked;
        (self.state, self.shift, self.target) = (outer, shift, target);
        let mut recording = Recording {
            scene: self.id,
            transform,
            place,
            seen: bounds.is_none().then_some((corner, visible)),
            prims: self.prims.split_off(prims),
            mask_refs: self.mask_refs.split_off(refs),
            masks: Vec::new(),
            ramps: Vec::new(),
            layers: self.layers.split_off(first as usize),
            order: self.order.split_off(order),
            clips: Vec::new(),
        };
        let before = prims as u32;
        recording.mask_refs.iter_mut().for_each(|r| r.prim -= before);
        recording.order.iter_mut().for_each(|layer| *layer -= first);
        for draw in recording.layers.iter_mut().flat_map(|layer| &mut layer.draws) {
            (draw.start, draw.end) = (draw.start - before, draw.end - before);
            if let Source::Layer(layer) = &mut draw.source {
                *layer -= first;
            }
        }
        for draw in &recording.layers[0].draws {
            for prim in &recording.prims[draw.start as usize..draw.end as usize] {
                let clip = (rect(&prim.clip), prim.clip_radii);
                if prim.flags & HAS_CLIP != 0 && !recording.clips.contains(&clip) {
                    recording.clips.push(clip);
                }
            }
        }
        let number = |r: &MaskRef| (r.mask, self.masks.entries[r.mask as usize].number);
        recording.masks = recording.mask_refs.iter().map(number).collect();
        recording.masks.sort_unstable();
        recording.masks.dedup();
        let ramps = recording.prims.iter().filter(|prim| prim.has_ramp()).map(Prim::ramp);
        recording.ramps = ramps.map(|row| (row as u32, self.ramps.hash(row))).collect();
        recording.ramps.sort_unstable();
        recording.ramps.dedup();
        recording
    }

    /// Draws a recording at the current position.
    ///
    /// Returns `false` without drawing anything if the recording is not valid any more, for example
    /// because the scale has changed. Record it again then.
    pub fn replay(&mut self, recording: &Recording) -> bool {
        const LEAST: f32 = 1.0 / 64.0;
        let (now, then) = (self.state.transform, recording.transform);
        let by = Point::new((now.e - then.e).round(), (now.f - then.f).round());
        let is_near = |a: f32, b: f32| (a - b).abs() < LEAST;
        if recording.scene != self.id
            || [now.a, now.b, now.c, now.d] != [then.a, then.b, then.c, then.d]
            || !(is_near(then.e + by.x, now.e) && is_near(then.f + by.y, now.f))
            || recording.place.is_some_and(|place| place != self.shift + by)
            || recording.seen.is_some_and(|seen| seen != (by, self.state.scissor))
            || !self.masks.keep(&recording.masks)
            || !self.ramps.keep(&recording.ramps)
        {
            return false;
        }
        self.is_place_used |= recording.place.is_some();
        let is_cut = |outer: Rounded| {
            recording
                .clips
                .iter()
                .any(|(rect, radii)| !is_within(&(rect.translate(by), *radii), &outer))
        };
        if self.state.clip.is_some_and(is_cut) {
            let [_, _, width, height] = recording.layers[0].bounds.map(|v| v as f32);
            self.save();
            self.push_layer(Rect::new(0.0, 0.0, width, height).translate(by), 1.0, None);
            self.copy(recording, by);
            self.restore();
        } else {
            self.copy(recording, by);
        }
        true
    }

    fn copy(&mut self, recording: &Recording, by: Point) {
        let State { alpha, scissor, clip, .. } = self.state;
        let layers = self.layers.len() as u32;
        let layer_at = |layer: u32| layers + layer - 1;
        self.order.extend(recording.order.iter().map(|&layer| layer_at(layer)));
        let mut areas = vec![(scissor, Point::ZERO)];
        for layer in &recording.layers[1..] {
            let [x, y, width, height] = layer.bounds.map(|v| v as f32);
            let whole = Rect::new(x, y, x + width, y + height).translate(by);
            let bounds = layer_bounds(&whole.intersect(&scissor));
            let [x, y, width, height] = bounds.map(|v| v as f32);
            let area = Rect::new(x, y, x + width, y + height);
            areas.push((area, Point::new(whole.x0 - x, whole.y0 - y)));
            self.layers.push(Layer { bounds, draws: Vec::with_capacity(layer.draws.len()) });
        }

        let all = recording.layers.iter().enumerate();
        let mut draws: Vec<_> =
            all.flat_map(|(i, l)| l.draws.iter().map(move |d| (i, d))).collect();
        draws.sort_by_key(|(_, draw)| draw.start);
        let mut masks = recording.mask_refs.iter().peekable();
        self.prims.reserve(recording.prims.len());
        for (layer, draw) in draws {
            let is_outer = layer == 0;
            let from = if let Source::Layer(layer) = draw.source { layer as usize } else { 0 };
            let start = self.prims.len() as u32;
            for index in draw.start..draw.end {
                let mut prim = recording.prims[index as usize];
                prim.move_by(by, areas[from].1);
                if prim.is_stretched() {
                    let shown = areas[from].0;
                    prim.paint = [0.0, 0.0, shown.width(), shown.height()];
                    prim = quad(prim, &shown);
                }
                prim.scissor = rect(&prim.scissor).intersect(&areas[layer].0).to_array();
                if is_outer {
                    if let (Some((rect, radii)), 0) = (clip, prim.flags & HAS_CLIP) {
                        (prim.clip, prim.clip_radii) = (rect.to_array(), radii);
                        prim.flags |= HAS_CLIP;
                    }
                    prim.fade(alpha);
                }
                let mask = masks.next_if(|mask| mask.prim == index);
                if prim.is_visible() {
                    let place = self.prims.len() as u32;
                    self.mask_refs.extend(mask.map(|mask| MaskRef { prim: place, ..*mask }));
                    self.prims.push(prim);
                }
            }
            let end = self.prims.len() as u32;
            if start == end {
                continue;
            }
            let source = match &draw.source {
                Source::Layer(layer) => Source::Layer(layer_at(*layer)),
                source => source.clone(),
            };
            let draw = Draw { start, end, source };
            if is_outer {
                self.append(draw);
            } else {
                self.layers[layer_at(layer as u32) as usize].draws.push(draw);
            }
        }
    }

    pub(super) fn next_id() -> u32 {
        static LAST: AtomicU32 = AtomicU32::new(0);
        LAST.fetch_add(1, Ordering::Relaxed) + 1
    }
}

impl Prim {
    fn is_visible(&self) -> bool {
        let ([x, y], [a, b, c, d]) = (self.center, self.basis.map(f32::abs));
        let [half_width, half_height] = self.half.map(|half| half + 1.0);
        let (width, height) = (a * half_width + c * half_height, b * half_width + d * half_height);
        let [left, top, right, bottom] = self.scissor;
        let is_empty = left >= right || top >= bottom;
        !is_empty
            && x - width < right
            && x + width > left
            && y - height < bottom
            && y + height > top
    }

    fn has_ramp(&self) -> bool {
        matches!(self.paint_kind(), paint::LINEAR | paint::RADIAL | paint::SWEEP)
    }

    fn move_by(&mut self, by: Point, cut: Point) {
        let shift = |at: &mut [f32], by: Point| {
            at[0] += by.x;
            at[1] += by.y;
        };
        shift(&mut self.center, by);
        shift(&mut self.scissor[..2], by);
        shift(&mut self.scissor[2..], by);
        if self.flags & HAS_CLIP != 0 {
            shift(&mut self.clip[..2], by);
            shift(&mut self.clip[2..], by);
        }
        match self.paint_kind() {
            paint::LINEAR | paint::RADIAL | paint::SWEEP => shift(&mut self.paint, by),
            paint::LAYER => {
                shift(&mut self.paint[..2], cut);
                shift(&mut self.paint[2..], cut);
                if self.is_stretched() {
                    shift(&mut self.radii, by);
                }
            }
            _ => {}
        }
    }

    fn fade(&mut self, alpha: f32) {
        if alpha < 1.0 {
            let own = (self.color >> 24) as f32;
            self.color = self.color & 0xff_ffff | ((own * alpha + 0.5) as u32) << 24;
        }
    }
}

fn rect([x0, y0, x1, y1]: &[f32; 4]) -> Rect {
    Rect::new(*x0, *y0, *x1, *y1)
}
