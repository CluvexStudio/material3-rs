use std::ops::Range;

use crate::color::Color;
use crate::mask::FastMap;
use crate::scene::Stops;

pub(crate) const RAMP_WIDTH: usize = 256;

pub(crate) const MAX_RAMPS: usize = 2048;

const KEEP_FRAMES: u32 = 2;

#[derive(Default)]
pub(crate) struct Ramps {
    pixels: Vec<u8>,
    rows: Vec<Ramp>,
    places: FastMap<u64, u32>,
    free: Vec<u32>,
    frame: u32,
}

struct Ramp {
    hash: u64,
    stops: Option<Stops>,
    last_used: u32,
}

impl Ramps {
    pub fn begin_frame(&mut self) {
        self.frame += 1;
        for ramp in &mut self.rows {
            if ramp.stops.is_some() && self.frame - ramp.last_used > KEEP_FRAMES {
                ramp.stops = None;
                self.places.remove(&ramp.hash);
            }
        }
        while self.rows.last().is_some_and(|ramp| ramp.stops.is_none()) {
            self.rows.pop();
        }
        self.pixels.truncate(self.rows.len() * RAMP_WIDTH * 4);
        self.free.clear();
        let free = self.rows.iter().enumerate().rev().filter(|(_, ramp)| ramp.stops.is_none());
        self.free.extend(free.map(|(row, _)| row as u32));
    }

    pub fn find(&mut self, stops: &Stops) -> usize {
        let hash = hash(stops);
        let place = self.places.get(&hash).map(|&row| row as usize);
        if let Some(row) = place
            && self.rows[row].stops.as_ref() == Some(stops)
        {
            self.rows[row].last_used = self.frame;
            return row;
        }
        let ramp = Ramp { hash, stops: Some(stops.clone()), last_used: self.frame };
        let row = match self.free.pop() {
            Some(row) => {
                self.rows[row as usize] = ramp;
                row as usize
            }
            None if self.rows.len() < MAX_RAMPS => {
                self.rows.push(ramp);
                self.pixels.resize(self.rows.len() * RAMP_WIDTH * 4, 0);
                self.rows.len() - 1
            }
            None => return MAX_RAMPS - 1,
        };
        self.places.insert(hash, row as u32);
        paint(stops, &mut self.pixels[bytes(row..row + 1)]);
        row
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn row(&self, row: usize) -> &[u8] {
        self.pixels(row..row + 1)
    }

    pub fn pixels(&self, rows: Range<usize>) -> &[u8] {
        &self.pixels[bytes(rows)]
    }

    pub fn hash(&self, row: usize) -> u64 {
        self.rows[row].hash
    }

    pub fn keep(&mut self, rows: &[(u32, u64)]) -> bool {
        let is_same = |&(row, hash): &(u32, u64)| {
            self.rows
                .get(row as usize)
                .is_some_and(|ramp| ramp.stops.is_some() && ramp.hash == hash)
        };
        let is_there = rows.iter().all(is_same);
        if is_there {
            rows.iter().for_each(|(row, _)| self.rows[*row as usize].last_used = self.frame);
        }
        is_there
    }

    pub fn changes(&self, known: &mut Vec<u64>) -> Vec<Range<usize>> {
        let mut changes: Vec<Range<usize>> = Vec::new();
        known.resize(known.len().max(self.rows.len()), 0);
        for (row, (ramp, known)) in self.rows.iter().zip(known).enumerate() {
            if ramp.stops.is_none() || ramp.hash == *known {
                continue;
            }
            *known = ramp.hash;
            match changes.last_mut() {
                Some(last) if last.end == row => last.end += 1,
                _ => changes.push(row..row + 1),
            }
        }
        changes
    }
}

fn bytes(rows: Range<usize>) -> Range<usize> {
    rows.start * RAMP_WIDTH * 4..rows.end * RAMP_WIDTH * 4
}

fn hash(stops: &[(f32, Color)]) -> u64 {
    let numbers = stops.iter().flat_map(|(at, color)| [*at, color.r, color.g, color.b, color.a]);
    numbers.fold(stops.len() as u64 + 1, |hash, number| {
        let mixed = (hash.rotate_left(23) ^ u64::from(number.to_bits()))
            .wrapping_mul(0x9e37_79b9_7f4a_7c15);
        mixed ^ mixed >> 29
    })
}

fn paint(stops: &[(f32, Color)], row: &mut [u8]) {
    let mut next = 0;
    for (i, texel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let t = i as f32 / (RAMP_WIDTH - 1) as f32;
        while stops.get(next).is_some_and(|&(offset, _)| offset <= t) {
            next += 1;
        }
        let color = match (next.checked_sub(1).map(|i| stops[i]), stops.get(next)) {
            (Some((a, from)), Some(&(b, to))) => {
                let t = (t - a) / (b - a).max(1e-6);
                Color::new(
                    from.r + (to.r - from.r) * t,
                    from.g + (to.g - from.g) * t,
                    from.b + (to.b - from.b) * t,
                    from.a + (to.a - from.a) * t,
                )
            }
            (Some((_, color)), None) | (None, Some(&(_, color))) => color,
            (None, None) => Color::TRANSPARENT,
        };
        let premultiplied = [color.r, color.g, color.b].map(|c| c * color.a);
        let [r, g, b] = premultiplied.map(|c| (c * 255.0 + 0.5) as u8);
        *texel = [r, g, b, (color.a * 255.0 + 0.5) as u8];
    }
}
