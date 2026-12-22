use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use linebender_resource_handle::FontData;
use skrifa::instance::{LocationRef, NormalizedCoord, Size as FontSize};
use skrifa::outline::OutlinePen;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::color::Color;
use crate::emoji::{self, Picture};
use crate::geom::{Affine, Point, Rect};
use crate::path::{Path, PathBuilder, PathWatch, Stroke, flatten, stroke_outline};
use crate::raster::{Mask, Rasterizer};
use crate::scene::round;

pub(crate) const TOLERANCE: f32 = 0.05;
const KEEP_FRAMES: u32 = 90;
const MAX_COVERAGE_BYTES: usize = 24 << 20;
const MAX_ENTRIES: usize = 16 << 10;

#[derive(Default)]
pub(crate) struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(26) ^ value).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    fn write_u32(&mut self, value: u32) {
        self.write_u64(value as u64);
    }

    fn write_u8(&mut self, value: u8) {
        self.write_u64(value as u64);
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

pub(crate) type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;

#[derive(Clone, PartialEq, Eq, Hash)]
struct InstanceKey {
    font: u64,
    index: u32,
    matrix: [u32; 4],
    embolden: bool,
    coords: Vec<i16>,
}

struct Instance {
    font: FontData,
    matrix: Affine,
    size: f32,
    embolden: f32,
    coords: Vec<NormalizedCoord>,
    is_colored: bool,
}

#[derive(PartialEq, Eq, Hash)]
struct PathKey {
    path: u64,
    matrix: [u32; 4],
    subpixel: (u8, u8),
    stroke: Option<(u32, crate::path::Cap, crate::path::Join)>,
}

pub(crate) struct Entry {
    pub mask: Mask,
    pub number: u32,
    used: u32,
    pub slots: Vec<[u16; 2]>,
    pub epoch: u32,
}

#[derive(Default)]
pub(crate) struct MaskCache {
    pub entries: Vec<Entry>,
    free: Vec<u32>,
    glyphs: FastMap<(u32, u32), u32>,
    paths: FastMap<PathKey, (u32, PathWatch)>,
    instance_ids: FastMap<InstanceKey, u32>,
    instances: Vec<Instance>,
    pictures: FastMap<(u32, u32), (Option<Picture>, u32)>,
    raster: Rasterizer,
    frame: u32,
    bytes: usize,
    last_number: u32,
}

impl MaskCache {
    pub fn begin_frame(&mut self) {
        self.frame += 1;
        let full =
            self.bytes > MAX_COVERAGE_BYTES || self.entries.len() - self.free.len() > MAX_ENTRIES;
        if full || self.frame.is_multiple_of(KEEP_FRAMES) {
            self.evict(full);
        }
    }

    fn evict(&mut self, full: bool) {
        let horizon = if full { self.frame.saturating_sub(KEEP_FRAMES) } else { 0 };
        let entries = &mut self.entries;
        let free = &mut self.free;
        let bytes = &mut self.bytes;
        let last = self.frame - 1;
        let mut keep = |id: u32, gone: bool| {
            let entry = &mut entries[id as usize];
            if entry.used >= horizon && (!gone || entry.used == last) {
                return true;
            }
            *bytes -= entry.mask.coverage.len();
            (entry.mask, entry.number) = (Mask::default(), 0);
            free.push(id);
            false
        };
        self.glyphs.retain(|_, id| keep(*id, false));
        self.paths.retain(|_, (id, path)| keep(*id, path.is_gone()));
        self.pictures.retain(|_, (_, used)| *used >= horizon);
    }

    fn insert(&mut self, mask: Mask) -> u32 {
        self.bytes += mask.coverage.len();
        self.last_number += 1;
        let number = self.last_number;
        let entry = Entry { mask, number, used: self.frame, slots: Vec::new(), epoch: 0 };
        match self.free.pop() {
            Some(id) => {
                self.entries[id as usize] = entry;
                id
            }
            None => {
                self.entries.push(entry);
                self.entries.len() as u32 - 1
            }
        }
    }

    pub fn keep(&mut self, masks: &[(u32, u32)]) -> bool {
        let is_same = |&(id, number): &(u32, u32)| {
            self.entries.get(id as usize).is_some_and(|entry| entry.number == number)
        };
        let is_there = masks.iter().all(is_same);
        if is_there {
            masks.iter().for_each(|(id, _)| self.entries[*id as usize].used = self.frame);
        }
        is_there
    }

    pub fn instance(
        &mut self,
        font: &FontData,
        size: f32,
        coords: &[i16],
        embolden: bool,
        linear: &Affine,
    ) -> u32 {
        let key = InstanceKey {
            font: font.data.id(),
            index: font.index,
            matrix: [linear.a, linear.b, linear.c, linear.d].map(|v| (v * size).to_bits()),
            embolden,
            coords: coords.to_vec(),
        };
        if let Some(&id) = self.instance_ids.get(&key) {
            return id;
        }
        let id = self.instances.len() as u32;
        let read = FontRef::from_index(font.data.data(), font.index);
        self.instances.push(Instance {
            is_colored: read.is_ok_and(|font| emoji::is_colored(&font)),
            font: font.clone(),
            matrix: Affine { e: 0.0, f: 0.0, ..*linear } * Affine::scale(1.0, -1.0),
            size,
            embolden: if embolden { size * linear.mean_scale() / 28.0 } else { 0.0 },
            coords: coords.iter().map(|&c| NormalizedCoord::from_bits(c)).collect(),
        });
        self.instance_ids.insert(key, id);
        id
    }

    pub fn is_colored(&self, instance: u32) -> bool {
        self.instances[instance as usize].is_colored
    }

    pub fn picture(&mut self, instance: u32, glyph: u32, text_color: Color) -> Option<Picture> {
        let i = &self.instances[instance as usize];
        let paint = || {
            let font = FontRef::from_index(i.font.data.data(), i.font.index).ok()?;
            let size = i.size * i.matrix.mean_scale();
            emoji::picture(&font, &i.coords, glyph, size, text_color)
        };
        let (picture, used) =
            self.pictures.entry((instance, glyph)).or_insert_with(|| (paint(), 0));
        *used = self.frame;
        let other = |p: &Picture| p.text_color.is_some_and(|color| color != text_color);
        if picture.as_ref().is_some_and(other) {
            *picture = paint();
        }
        picture.clone()
    }

    pub fn glyph(&mut self, instance: u32, glyph: u32, subpixel: u32) -> u32 {
        let key = (instance, glyph << 2 | subpixel);
        if let Some(&id) = self.glyphs.get(&key) {
            self.entries[id as usize].used = self.frame;
            return id;
        }
        let i = &self.instances[instance as usize];
        let mut pen = Pen::new(Affine { e: subpixel as f32 * 0.25, ..i.matrix });
        if let Ok(font) = FontRef::from_index(i.font.data.data(), i.font.index)
            && let Some(outline) = font.outline_glyphs().get(GlyphId::new(glyph))
        {
            let _ = outline.draw((FontSize::new(i.size), LocationRef::new(&i.coords)), &mut pen);
        }
        let path = pen.finish();
        self.raster.begin();
        let contours = flatten(&path, &Affine::IDENTITY, TOLERANCE);
        for contour in &contours {
            self.raster.polygon(&contour.points);
        }
        if i.embolden > 0.0 {
            for outline in stroke_outline(&contours, &Stroke::round(i.embolden)) {
                self.raster.polygon(&outline);
            }
        }
        let mask = self.raster.finish(None);
        let id = self.insert(mask);
        self.glyphs.insert(key, id);
        id
    }

    pub fn path(
        &mut self,
        path: &Path,
        stroke: Option<&Stroke>,
        m: &Affine,
        visible: &Rect,
    ) -> (u32, (i32, i32)) {
        const PHASES: f32 = 8.0;
        let split = |v: f32| {
            let phase = round(v * PHASES);
            let pixel = (phase / PHASES).floor();
            (pixel, (phase - pixel * PHASES) as u8)
        };
        let ((x, phase_x), (y, phase_y)) = (split(m.e), split(m.f));
        let (subpixel, at) = ((phase_x, phase_y), (x as i32, y as i32));
        let scale = m.mean_scale();
        let key = PathKey {
            path: path.id(),
            matrix: [m.a, m.b, m.c, m.d].map(f32::to_bits),
            subpixel,
            stroke: stroke.map(|s| (s.width.to_bits(), s.cap, s.join)),
        };
        if let Some(&(id, _)) = self.paths.get(&key) {
            self.entries[id as usize].used = self.frame;
            return (id, at);
        }

        let local = Affine { e: subpixel.0 as f32 / PHASES, f: subpixel.1 as f32 / PHASES, ..*m };
        self.raster.begin();
        match stroke {
            None => {
                for contour in flatten(path, &local, TOLERANCE) {
                    self.raster.polygon(&contour.points);
                }
            }
            Some(stroke) => {
                let width = stroke.width * scale;
                let tolerance = TOLERANCE / (1.0 + width * 0.05);
                let contours = flatten(path, &local, tolerance);
                for outline in stroke_outline(&contours, &Stroke { width, ..*stroke }) {
                    self.raster.polygon(&outline);
                }
            }
        }
        let extent = m.map_rect(&path.bounds());
        let oversized = extent.width() > 4.0 * visible.width().max(1024.0)
            || extent.height() > 4.0 * visible.height().max(1024.0);
        let clip = oversized.then(|| visible.translate(Point::new(-x, -y)));
        let mask = self.raster.finish(clip);
        let id = self.insert(mask);
        if oversized {
            let unique = PathKey { path: u64::MAX - id as u64, ..key };
            if let Some((stale, _)) = self.paths.insert(unique, (id, path.watch()))
                && stale != id
            {
                self.free.push(stale);
            }
        } else {
            self.paths.insert(key, (id, path.watch()));
        }
        (id, at)
    }
}

pub(crate) struct Pen {
    matrix: Affine,
    path: PathBuilder,
}

impl Pen {
    pub fn new(matrix: Affine) -> Self {
        Self { matrix, path: PathBuilder::default() }
    }

    pub fn finish(self) -> Path {
        self.path.finish()
    }

    fn map(&self, x: f32, y: f32) -> Point {
        self.matrix.apply(Point::new(x, y))
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.map(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.map(x, y));
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.path.quad_to(self.map(cx, cy), self.map(x, y));
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.path.cubic_to(self.map(ax, ay), self.map(bx, by), self.map(x, y));
    }

    fn close(&mut self) {
        self.path.close();
    }
}
