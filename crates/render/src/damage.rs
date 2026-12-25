use crate::color::Color;
use crate::mask::FastMap;
use crate::scene::{Draw, Prim, Scene, Source, coverage, paint};

const PICTURES: usize = 4;
const LONGEST_PAUSE: u32 = 8;
const MOST_PLACES: usize = 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Area {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
}

impl Area {
    pub fn new([left, top, width, height]: [u32; 4]) -> Self {
        let [left, top, right, bottom] = [left, top, left + width, top + height].map(|v| v as u16);
        Self { left, top, right, bottom }
    }

    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub fn parts(&self) -> [i32; 4] {
        let [left, top, right, bottom] =
            [self.left, self.top, self.right, self.bottom].map(i32::from);
        [left, top, (right - left).max(0), (bottom - top).max(0)]
    }

    pub fn pixels(&self) -> u32 {
        let [_, _, width, height] = self.parts().map(|v| v as u32);
        width * height
    }

    pub fn intersect(&self, other: &Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn is_most_of(&self, whole: &Self) -> bool {
        self.pixels() / 3 >= whole.pixels() / 4
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Quad {
    content: u64,
    area: Area,
}

#[derive(Default)]
pub(crate) struct Damage {
    quads: Vec<Quad>,
    base: Option<((u32, u32), Color, u32)>,
    earlier: Vec<Area>,
    pause: (u32, u32),
}

impl Damage {
    pub fn compare(
        &mut self,
        scene: &Scene,
        epoch: u32,
        background: Color,
        is_useful: bool,
    ) -> Area {
        let whole = Area::new(scene.layers[0].bounds);
        let has_stretched = scene.prims.iter().any(Prim::is_stretched);
        if self.pause.0 > 0 || has_stretched {
            self.pause.0 = self.pause.0.saturating_sub(1);
            self.base = None;
            return whole;
        }
        let base = Some((scene.size(), background, epoch));
        let is_known = std::mem::replace(&mut self.base, base) == base;
        let last = std::mem::replace(&mut self.quads, quads(scene));
        if !is_known {
            return whole;
        }
        if !is_useful {
            return if last == self.quads { Area::default() } else { whole };
        }
        let area = difference(&last, &self.quads);
        if area.is_most_of(&whole) {
            let pause = (self.pause.1 * 2).clamp(1, LONGEST_PAUSE);
            self.pause = (pause, pause);
            return whole;
        }
        self.pause = (0, 0);
        area
    }

    pub fn forget(&mut self) {
        self.base = None;
    }

    pub fn area(&mut self, changed: Area, whole: Area, age: usize) -> Area {
        let missed = age.checked_sub(1).and_then(|count| self.earlier.get(..count));
        let area = missed.map_or(whole, |missed| missed.iter().copied().fold(changed, Area::union));
        self.earlier.truncate(PICTURES - 1);
        self.earlier.insert(0, changed);
        if area.is_most_of(&whole) { whole } else { area }
    }

    pub fn cull(&self, scene: &Scene, area: Area) -> Option<(Vec<Prim>, Vec<Option<Vec<Draw>>>)> {
        let is_visible = |quad: &Quad| !quad.area.intersect(&area).is_empty();
        let count = self.quads.iter().filter(|quad| is_visible(quad)).count();
        if count / 3 >= scene.prims.len() / 4 {
            return None;
        }
        let (mut prims, mut layers) = (Vec::with_capacity(count), vec![None; scene.layers.len()]);
        layers[0] = Some(Vec::new());
        for &index in scene.order.iter().rev() {
            let index = index as usize;
            let Some(mut draws) = layers[index].take() else { continue };
            for draw in &scene.layers[index].draws {
                let (start, quads) = (prims.len() as u32, draw.start as usize..draw.end as usize);
                let seen = quads.filter(|&i| is_visible(&self.quads[i]));
                prims.extend(seen.map(|i| scene.prims[i]));
                let end = prims.len() as u32;
                if start < end {
                    if let Source::Layer(layer) = draw.source {
                        layers[layer as usize] = Some(Vec::new());
                    }
                    draws.push(Draw { start, end, source: draw.source.clone() });
                }
            }
            layers[index] = Some(draws);
        }
        Some((prims, layers))
    }
}

fn quads(scene: &Scene) -> Vec<Quad> {
    let mut layers = vec![0u64; scene.layers.len()];
    for &index in scene.order.iter().rev() {
        for draw in &scene.layers[index as usize].draws {
            let Source::Layer(layer) = draw.source else { continue };
            let prims = &scene.prims[draw.start as usize..draw.end as usize];
            for prim in prims.iter().filter(|prim| prim.paint_kind() == paint::LAYER) {
                let seed = layers[layer as usize].rotate_left(5) ^ layers[index as usize];
                layers[layer as usize] = content(prim, seed) | 1;
            }
        }
    }
    let mut quads = vec![Quad::default(); scene.prims.len()];
    for (layer, &seed) in scene.layers.iter().zip(&layers) {
        for draw in &layer.draws {
            for i in draw.start as usize..draw.end as usize {
                let prim = &scene.prims[i];
                let paint = match (prim.paint_kind(), &draw.source) {
                    (paint::IMAGE, Source::Image(image)) => image.id(),
                    (paint::LINEAR | paint::RADIAL | paint::SWEEP, _) => {
                        scene.ramps.hash(prim.ramp())
                    }
                    _ => 0,
                };
                let content = content(prim, seed ^ paint.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                quads[i] = Quad { content, area: area(prim) };
            }
        }
    }
    quads
}

fn content(prim: &Prim, seed: u64) -> u64 {
    let prim = Prim { flags: prim.flags & 0xff, ..*prim };
    hash(seed, bytemuck::cast_slice(std::slice::from_ref(&prim)))
}

fn area(prim: &Prim) -> Area {
    let edge = if prim.coverage() <= coverage::STROKE { 1.0 } else { 0.0 };
    let (width, height) = (prim.half[0] + edge, prim.half[1] + edge);
    let [a, b, c, d] = prim.basis.map(f32::abs);
    let (x, y) = (a * width + c * height, b * width + d * height);
    let ([left, top], scissor) = (prim.center, prim.scissor);
    Area {
        left: (left - x).max(scissor[0]).floor() as u16,
        top: (top - y).max(scissor[1]).floor() as u16,
        right: (left + x).min(scissor[2]).ceil() as u16,
        bottom: (top + y).min(scissor[3]).ceil() as u16,
    }
}

fn hash(seed: u64, words: &[u32]) -> u64 {
    const FACTORS: [u64; 2] = [0xa076_1d64_78bd_642f, 0xe703_7ed1_a0b4_28db];
    let (mut sum, mut step) = (seed, 0u64);
    for words in words.chunks(4) {
        let word = |i: usize| u64::from(words.get(i).copied().unwrap_or(0));
        let (a, b) = (word(0) | word(1) << 32, word(2) | word(3) << 32);
        step = step.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let a = a ^ FACTORS[0].wrapping_add(step);
        let product = u128::from(a) * u128::from(b ^ FACTORS[1].wrapping_sub(step));
        sum = sum.wrapping_add(product as u64 ^ (product >> 64) as u64);
    }
    sum
}

fn difference(old: &[Quad], new: &[Quad]) -> Area {
    let is_same = |(a, b): &(&Quad, &Quad)| a.content == b.content;
    let same = old.iter().zip(new).take_while(is_same).count();
    let (old, new) = (&old[same..], &new[same..]);
    let same = old.iter().rev().zip(new.iter().rev()).take_while(is_same).count();
    let (old, new) = (&old[..old.len() - same], &new[..new.len() - same]);

    let step = 1 + old.len() / MOST_PLACES;
    let mut places = FastMap::with_capacity_and_hasher(old.len() / step + 1, Default::default());
    let mut later = vec![None; old.len() / step + 1];
    for i in (0..old.len()).step_by(step).rev() {
        later[i / step] = places.insert(old[i].content, Some(i)).flatten();
    }
    let mut pairs: Vec<(u32, u32, Option<u32>)> = Vec::with_capacity(new.len());
    let mut ends: Vec<u32> = Vec::with_capacity(new.len());
    let (mut j, mut first) = (0, 0);
    while j < new.len() {
        let place = places.get_mut(&new[j].content);
        let Some((place, i)) = place.and_then(|place| place.map(|i| (place, i))) else {
            j += 1;
            continue;
        };
        *place = later[i / step];
        let around = old[..i].iter().rev().zip(new[first..j].iter().rev());
        let before = around.take_while(is_same).count();
        let count = before + old[i..].iter().zip(&new[j..]).take_while(is_same).count();
        let (i, start) = (i - before, j - before);
        let length = ends.partition_point(|&end| (pairs[end as usize].0 as usize) < i);
        for k in 0..count {
            let (pair, last) = (pairs.len() as u32, (length + k).checked_sub(1).map(|n| ends[n]));
            match ends.get_mut(length + k) {
                Some(end) => *end = pair,
                None => ends.push(pair),
            }
            pairs.push(((i + k) as u32, (start + k) as u32, last));
        }
        j = start + count;
        first = j;
    }

    let mut area = Area::default();
    let mut add = |quads: &[Quad]| area = quads.iter().fold(area, |area, q| area.union(q.area));
    let (mut old, mut new, mut pair) = (old, new, ends.last().copied());
    while let Some((i, j, before)) = pair.map(|pair| pairs[pair as usize]) {
        add(&old[i as usize + 1..]);
        add(&new[j as usize + 1..]);
        (old, new, pair) = (&old[..i as usize], &new[..j as usize], before);
    }
    add(old);
    add(new);
    area
}
