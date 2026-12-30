use std::ops::Range;

use crate::geom::{Point, Rect};

const CELL: usize = 16;
const SINGLE_MASK: usize = 48;
const MAX_RUN: usize = 64;
const SLICES: usize = 16;
const LEAST: f32 = 1.0 / 255.0;
const TWICE: f32 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tile {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub data: u32,
}

impl Tile {
    pub const SOLID: u32 = u32::MAX;

    pub fn is_solid(&self) -> bool {
        self.data == Self::SOLID
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Mask {
    pub origin: (i32, i32),
    pub tiles: Vec<Tile>,
    pub coverage: Vec<u8>,
}

type Column = [f32; CELL];

#[derive(Clone, Copy)]
struct Edge {
    x: f32,
    top: f32,
    bottom: f32,
    slope: f32,
    direction: f32,
    turns: [bool; 2],
}

impl Edge {
    fn at(&self, y: f32) -> f32 {
        self.x + (y - self.top) * self.slope
    }
}

struct Crossing {
    edge: Edge,
    is_there: bool,
    from: f32,
    to: f32,
}

impl Crossing {
    fn is_left_of(&self, other: &Self) -> bool {
        self.from + self.to <= other.from + other.to
    }
}

#[derive(Default)]
pub(crate) struct Rasterizer {
    edges: Vec<Edge>,
    bounds: Option<Rect>,
    is_left: bool,
    is_right: bool,
    near: Vec<Edge>,
    cover: Vec<Column>,
    active: Vec<bool>,
    signs: [bool; 2],
    above: Vec<f32>,
    cuts: Vec<f32>,
    crossings: Vec<Crossing>,
}

impl Rasterizer {
    pub fn begin(&mut self) {
        self.edges.clear();
        self.bounds = None;
        (self.is_left, self.is_right) = (false, false);
    }

    pub fn polygon(&mut self, points: &[Point]) {
        let Some(&last) = points.last() else { return };
        let mut previous = last;
        let mut area = 0.0;
        let first = self.edges.len();
        for &p in points {
            area += (previous.x - last.x) * (p.y - last.y) - (p.x - last.x) * (previous.y - last.y);
            let (a, b, direction) =
                if previous.y < p.y { (previous, p, 1.0) } else { (p, previous, -1.0) };
            previous = p;
            let height = b.y - a.y;
            let slope = (b.x - a.x) / height;
            if height > 0.0 && height.is_finite() && slope.is_finite() {
                let (x, top, bottom, turns) = (a.x, a.y, b.y, [false; 2]);
                self.edges.push(Edge { x, top, bottom, slope, direction, turns });
                let area = Rect::new(a.x.min(b.x), a.y, a.x.max(b.x), b.y);
                self.bounds = Some(self.bounds.map_or(area, |bounds| bounds.union(&area)));
            }
        }
        self.is_left |= area < 0.0;
        self.is_right |= area > 0.0;

        let edges = &mut self.edges[first..];
        for i in 0..edges.len() {
            let pair = [i, (i + 1) % edges.len()];
            let [here, next] = pair.map(|i| edges[i].direction);
            if here != next {
                pair.into_iter().for_each(|i| edges[i].turns[(here > next) as usize] = true);
            }
        }
    }

    pub fn finish(&mut self, clip: Option<Rect>) -> Mask {
        let bounds = match (self.bounds, clip) {
            (Some(bounds), Some(clip)) => bounds.intersect(&clip),
            (bounds, _) => bounds.unwrap_or(Rect::ZERO),
        };
        if bounds.is_empty() {
            return Mask::default();
        }
        let (x0, y0) = (bounds.x0.floor(), bounds.y0.floor());
        let (w, h) = ((bounds.x1.ceil() - x0) as usize, (bounds.y1.ceil() - y0) as usize);
        let (w, h) = (w.min(u16::MAX as usize), h.min(u16::MAX as usize));
        for edge in &mut self.edges {
            *edge = Edge { x: edge.x - x0, top: edge.top - y0, bottom: edge.bottom - y0, ..*edge };
        }
        if h > CELL || clip.is_some() {
            self.edges.sort_unstable_by(|a, b| b.top.total_cmp(&a.top));
        }
        self.near.clear();
        self.signs = [false; 2];
        self.above.clear();
        self.above.resize(w, 0.0);
        self.cover.clear();
        self.cover.resize(w + 3, [0.0; CELL]);
        let mut mask = Mask { origin: (x0 as i32, y0 as i32), ..Mask::default() };
        if w <= SINGLE_MASK && h <= SINGLE_MASK {
            self.single(w, h, &mut mask);
        } else {
            self.tiled(w, h, &mut mask);
        }
        mask
    }

    fn single(&mut self, w: usize, h: usize, mask: &mut Mask) {
        mask.coverage.reserve_exact(w * h);
        for top in (0..h).step_by(CELL) {
            let rows = CELL.min(h - top);
            self.active.clear();
            self.active.resize(w.div_ceil(CELL), true);
            self.band(w, top, rows);
            self.write(0..w, rows, &mut mask.coverage);
            self.cover.fill([0.0; CELL]);
        }
        mask.tiles.push(Tile { x: 0, y: 0, w: w as u16, h: h as u16, data: 0 });
    }

    fn tiled(&mut self, w: usize, h: usize, mask: &mut Mask) {
        let columns = w.div_ceil(CELL);
        let mut open: Vec<usize> = Vec::new();
        for top in (0..h).step_by(CELL) {
            let rows = CELL.min(h - top);
            self.active.clear();
            self.active.resize(columns, false);
            self.band(w, top, rows);
            self.spread(rows);

            let mut inside = false;
            let mut solids = Vec::new();
            let mut column = 0;
            while column < columns {
                let start = column;
                let is_active = self.active[column];
                while column < columns
                    && self.active[column] == is_active
                    && !(is_active && column - start == MAX_RUN)
                {
                    column += 1;
                }
                let (x, end) = (start * CELL, (column * CELL).min(w));
                let mut tile = Tile {
                    x: x as u16,
                    y: top as u16,
                    w: (end - x) as u16,
                    h: rows as u16,
                    data: Tile::SOLID,
                };
                if is_active {
                    tile.data = mask.coverage.len() as u32;
                    self.write(x..end, rows, &mut mask.coverage);
                    inside = to_byte(self.cover[end - 1][0]) > 127;
                    mask.tiles.push(tile);
                } else if inside {
                    let above = open.iter().copied().find(|&i| {
                        let above = &mask.tiles[i];
                        above.x == tile.x && above.w == tile.w
                    });
                    match above {
                        Some(i) => {
                            mask.tiles[i].h += tile.h;
                            solids.push(i);
                        }
                        None => {
                            solids.push(mask.tiles.len());
                            mask.tiles.push(tile);
                        }
                    }
                }
            }
            open = solids;
            active(&mut self.cover, &self.active).for_each(|column| *column = [0.0; CELL]);
        }
    }

    fn spread(&mut self, rows: usize) {
        for cell in 1..self.active.len() {
            if self.active[cell] || !self.active[cell - 1] {
                continue;
            }
            let last = self.cover[cell * CELL - 1];
            let is_empty = last[..rows].iter().all(|part| part.abs() < LEAST);
            let is_full = last[..rows].iter().all(|part| part.abs() > 1.0 - LEAST);
            if !is_empty && !is_full {
                self.active[cell] = true;
                self.cover.iter_mut().skip(cell * CELL).take(CELL).for_each(|c| *c = last);
            }
        }
    }

    fn band(&mut self, w: usize, top: usize, rows: usize) {
        let (from, to) = (top as f32, (top + rows) as f32);
        self.near.retain(|edge| edge.bottom > from);
        while let Some(edge) = self.edges.pop_if(|edge| edge.top < to) {
            if edge.bottom > from {
                self.near.push(edge);
            }
        }
        let last_cell = self.active.len() - 1;
        let mut turning_edges = 0;
        for edge in &self.near {
            let (left, right) = accumulate(&mut self.cover, w, from, to, edge);
            let first = (left.max(0.0) as usize / CELL).min(last_cell);
            let last = ((right.max(0.0) + 1.0) as usize / CELL).min(last_cell);
            self.active[first..=last].fill(true);
            for (y, turns) in [edge.top, edge.bottom].into_iter().zip(edge.turns) {
                turning_edges += (turns && y > to - 1.0 && y < to) as usize;
            }
        }

        let (mut sum, mut low, mut high) = ([0.0; CELL], [0.0; CELL], [0.0; CELL]);
        for column in active(&mut self.cover[..w], &self.active) {
            for row in 0..CELL {
                let value = sum[row] + column[row];
                sum[row] = value;
                column[row] = value;
                low[row] = if value < low[row] { value } else { low[row] };
                high[row] = if value > high[row] { value } else { high[row] };
            }
        }

        let is_any = |values: [f32; CELL], limit: f32| values.iter().any(|v| v.abs() > limit);
        let signs = [is_any(low, LEAST), is_any(high, LEAST)];
        let is_mixed = [0, 1].iter().all(|i| signs[*i] || self.signs[*i]);
        let is_mixed = is_mixed || is_any(low, TWICE) || is_any(high, TWICE);
        let mut unclear = if is_mixed { self.meetings(w) } else { 0 };
        if self.is_left && self.is_right && turning_edges > 2 {
            unclear |= 1 << (rows - 1);
        }
        self.signs = signs;
        self.remember(w, rows);
        let mut again = [0.0; CELL];
        (0..rows).filter(|row| unclear >> row & 1 == 1).for_each(|row| again[row] = 1.0);
        if again == [0.0; CELL] {
            return;
        }
        for column in active(&mut self.cover[..w], &self.active) {
            (0..CELL).for_each(|row| column[row] *= 1.0 - again[row]);
        }
        for row in (0..rows).filter(|row| again[*row] != 0.0) {
            self.resolve(w, top, row);
        }
        let mut sum = [0.0; CELL];
        for column in active(&mut self.cover[..w], &self.active) {
            for row in 0..CELL {
                sum[row] += column[row] * again[row];
                column[row] = column[row] * (1.0 - again[row]) + sum[row];
            }
        }
    }

    fn meetings(&self, w: usize) -> u32 {
        let cells = self.above.chunks(CELL).zip(self.cover[..w].chunks(CELL)).zip(&self.active);
        let cells = cells.filter(|(_, is_active)| **is_active);
        let columns = cells.flat_map(|((above, cover), _)| above.iter().zip(cover));
        let (mut meetings, mut before) = (0, [[0; 4]; 2]);
        for (above, column) in columns {
            let here = [
                around(*above, column, |v| v < -LEAST),
                around(*above, column, |v| v > LEAST),
                around(*above, column, |v| v.abs() < 2.0 - TWICE),
                around(*above, column, |v| v.abs() > TWICE),
            ];
            let near: [u32; 4] = std::array::from_fn(|i| before[0][i] | before[1][i] | here[i]);
            meetings |= near[0] & near[1] | near[2] & near[3];
            before = [before[1], here];
        }
        meetings >> 1
    }

    fn remember(&mut self, w: usize, rows: usize) {
        let mut last = 0.0;
        let cells = self.above.chunks_mut(CELL).zip(self.cover[..w].chunks(CELL));
        for ((above, cover), is_active) in cells.zip(&self.active) {
            for (above, column) in above.iter_mut().zip(cover) {
                last = if *is_active { column[rows - 1] } else { last };
                *above = last;
            }
        }
    }

    fn resolve(&mut self, w: usize, top: usize, row: usize) {
        let (above, below) = ((top + row) as f32, (top + row + 1) as f32);
        let here = self.near.iter().filter(|edge| edge.top < below && edge.bottom > above);
        self.crossings.clear();
        self.crossings.extend(here.map(|edge| {
            let middle = edge.at((above + 0.5).clamp(edge.top, edge.bottom));
            Crossing { edge: *edge, is_there: false, from: middle, to: middle }
        }));
        self.crossings.sort_unstable_by(|a, b| a.from.total_cmp(&b.from));

        self.cuts.clear();
        self.cuts.extend([above, below]);
        let ends = self.crossings.iter().flat_map(|c| [c.edge.top, c.edge.bottom]);
        self.cuts.extend(ends.filter(|y| *y > above && *y < below).take(SLICES));
        self.cuts.sort_unstable_by(f32::total_cmp);
        let is_exact = self.cuts.len() <= SLICES / 2
            && !(1..self.cuts.len()).any(|i| {
                self.enter(self.cuts[i - 1], self.cuts[i]);
                !self.is_in_order()
            });
        if !is_exact {
            self.cuts.clear();
            self.cuts.extend((0..=SLICES).map(|i| above + i as f32 / SLICES as f32));
        }
        for i in 1..self.cuts.len() {
            let (from, to) = (self.cuts[i - 1], self.cuts[i]);
            self.enter(from, to);
            let mut winding = 0.0;
            for crossing in self.crossings.iter().filter(|crossing| crossing.is_there) {
                let was_inside = winding != 0.0;
                winding += crossing.edge.direction;
                if was_inside != (winding != 0.0) {
                    let height = if was_inside { from - to } else { to - from };
                    add(&mut self.cover, w as f32, row, crossing.from, crossing.to, height);
                }
            }
        }
    }

    fn is_in_order(&self) -> bool {
        let there = self.crossings.iter().filter(|crossing| crossing.is_there);
        there.is_sorted_by(|a, b| a.from <= b.from && a.to <= b.to)
    }

    fn enter(&mut self, from: f32, to: f32) {
        let middle = (from + to) * 0.5;
        for crossing in &mut self.crossings {
            let edge = &crossing.edge;
            crossing.is_there = edge.top <= middle && middle < edge.bottom;
            crossing.from = edge.at(from.clamp(edge.top, edge.bottom));
            crossing.to = edge.at(to.clamp(edge.top, edge.bottom));
        }
        for k in 1..self.crossings.len() {
            let mut k = k;
            while k > 0 && !self.crossings[k - 1].is_left_of(&self.crossings[k]) {
                self.crossings.swap(k - 1, k);
                k -= 1;
            }
        }
    }

    fn write(&self, columns: Range<usize>, rows: usize, coverage: &mut Vec<u8>) {
        let (start, width) = (coverage.len(), columns.len());
        coverage.resize(start + width * rows, 0);
        let out = &mut coverage[start..];
        for (i, cell) in self.cover[columns].chunks(CELL).enumerate() {
            let mut bytes = [0; CELL * CELL];
            for (bytes, column) in bytes.as_chunks_mut::<CELL>().0.iter_mut().zip(cell) {
                (0..CELL).for_each(|row| bytes[row] = to_byte(column[row]));
            }
            let bytes = transpose(bytes);
            let rows = out.chunks_exact_mut(width).zip(bytes.as_chunks::<CELL>().0);
            for (row, bytes) in rows {
                row[i * CELL..][..cell.len()].copy_from_slice(&bytes[..cell.len()]);
            }
        }
    }
}

fn around(above: f32, column: &Column, is_it: impl Fn(f32) -> bool) -> u32 {
    let rows = (0..CELL).fold(0, |rows, row| rows | (is_it(column[row]) as u32) << row);
    let rows = rows << 1 | is_it(above) as u32;
    rows | rows << 1 | rows >> 1
}

fn transpose(mut bytes: [u8; CELL * CELL]) -> [u8; CELL * CELL] {
    for _ in 0..CELL.ilog2() {
        let (low, high) = bytes.split_at(CELL * CELL / 2);
        let mut mixed = [0; CELL * CELL];
        for (pair, (a, b)) in mixed.as_chunks_mut::<2>().0.iter_mut().zip(low.iter().zip(high)) {
            *pair = [*a, *b];
        }
        bytes = mixed;
    }
    bytes
}

fn to_byte(winding: f32) -> u8 {
    (smaller(winding.abs(), 1.0) * 255.0 + INTEGERS).to_bits() as u8
}

fn active<'a>(cover: &'a mut [Column], active: &'a [bool]) -> impl Iterator<Item = &'a mut Column> {
    cover
        .chunks_mut(CELL)
        .zip(active)
        .filter(|(_, is_active)| **is_active)
        .flat_map(|(cell, _)| cell)
}

fn accumulate(cover: &mut [Column], w: usize, from: f32, to: f32, edge: &Edge) -> (f32, f32) {
    let (top, bottom) = (edge.top.max(from), edge.bottom.min(to));
    let (a, b) = (edge.at(top), edge.at(bottom));
    let ends = if a < b { (a, b) } else { (b, a) };
    let limit = w as f32;
    if ends.0 >= limit {
        return ends;
    }
    let is_cut = ends.0 < 0.0 && ends.1 > 0.0 || ends.1 > limit;
    let (mut row, end) = ((top - from) as usize, (to - from) as usize);
    if edge.slope.abs() > 1.0 || is_cut {
        let (mut x, mut y) = (a, top);
        while y < bottom && row < end {
            let next_y = bottom.min(from + (row + 1) as f32);
            let next_x = edge.at(next_y);
            add(cover, limit, row, x, next_x, (next_y - y) * edge.direction);
            (x, y) = (next_x, next_y);
            row += 1;
        }
        return ends;
    }

    const LANES: usize = 4;
    row -= row % LANES;
    while row < end && from + (row as f32) < bottom {
        let start = from + row as f32;
        let mut columns = [0u32; LANES];
        let mut areas = [[0.0f32; LANES]; 3];
        for k in 0..LANES {
            let above = start + k as f32;
            let (y, next_y) = (greater(top, above), smaller(bottom, above + 1.0));
            let height = greater(next_y - y, 0.0) * edge.direction;
            let (x, next_x) = (edge.at(y), edge.at(next_y));
            let left = smaller(greater(smaller(x, next_x), 0.0), limit);
            let right = smaller(greater(greater(x, next_x), 0.0), limit);
            let first = floor(left);
            let width = right - left;
            let space = first + 1.0 - left;
            let part = smaller(space / greater(width, 1e-9), 1.0);
            let here = part * (space + greater(space - width, 0.0)) * 0.5;
            let missing = (1.0 - part) * greater(width - space, 0.0) * 0.5;
            columns[k] = (first + INTEGERS).to_bits() & 0x3f_ffff;
            areas[0][k] = height * here;
            areas[1][k] = height * (1.0 - missing - here);
            areas[2][k] = height * missing;
        }
        for k in 0..LANES {
            let first = columns[k] as usize;
            let out = &mut cover[first..first + 3];
            for (column, areas) in out.iter_mut().zip(&areas) {
                column[(row + k) % CELL] += areas[k];
            }
        }
        row += LANES;
    }
    ends
}

const INTEGERS: f32 = (1 << (f32::MANTISSA_DIGITS - 1)) as f32;

fn floor(x: f32) -> f32 {
    let near = (x + INTEGERS) - INTEGERS;
    if near > x { near - 1.0 } else { near }
}

fn greater(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

fn smaller(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

#[inline(always)]
fn add(cover: &mut [Column], limit: f32, row: usize, x: f32, next_x: f32, height: f32) {
    let (left, right) = if x < next_x { (x, next_x) } else { (next_x, x) };
    if left < 0.0 || right > limit {
        return add_cut(cover, limit, row, left, right, height);
    }
    let first = left as usize;
    let width = right - left;
    let space = first as f32 + 1.0 - left;
    if width <= space + 1.0 {
        let part = (space / width).min(1.0);
        let here = part * (space + (space - width).max(0.0)) * 0.5;
        let missing = (1.0 - part) * (width - space).max(0.0) * 0.5;
        let out = &mut cover[first..first + 3];
        out[0][row] += height * here;
        out[1][row] += height * (1.0 - missing - here);
        out[2][row] += height * missing;
        return;
    }
    let last = right as usize;
    let last = last + usize::from(right > last as f32) - first;
    let out = &mut cover[first..=first + last];
    let each = 1.0 / width;
    let head = 0.5 * each * space * space;
    let end = right - (first + last) as f32 + 1.0;
    let tail = 0.5 * each * end * end;
    out[0][row] += height * head;
    let second = each * (0.5 + space);
    out[1][row] += height * (second - head);
    for column in &mut out[2..last - 1] {
        column[row] += height * each;
    }
    out[last - 1][row] += height * (1.0 - (second + (last - 3) as f32 * each) - tail);
    out[last][row] += height * tail;
}

#[cold]
fn add_cut(cover: &mut [Column], limit: f32, row: usize, left: f32, right: f32, height: f32) {
    let each = height / greater(right - left, 1e-9);
    let before = smaller(greater(-left, 0.0) * each.abs(), height.abs()).copysign(height);
    cover[0][row] += before;
    let (left, right) = (greater(left, 0.0), smaller(right, limit));
    if left < right {
        add(cover, limit, row, left, right, (right - left) * each);
    }
}
