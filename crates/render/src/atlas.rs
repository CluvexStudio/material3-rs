use std::sync::atomic::{AtomicU32, Ordering};

use crate::raster::Tile;
use crate::scene::Scene;

const SIZE: u32 = 1024;

pub(crate) trait MaskTexture {
    fn resize(&mut self, size: u32);
    fn write(&mut self, area: [u32; 4], pixels: &[u8]);
}

pub(crate) struct Atlas {
    size: u32,
    most: u32,
    shelves: Vec<Shelf>,
    top: u32,
    epoch: u32,
}

struct Shelf {
    y: u32,
    height: u32,
    used: u32,
    written: u32,
}

struct New {
    shelf: usize,
    x: u32,
    mask: u32,
    tile: usize,
}

impl Atlas {
    pub fn new(most: u32, texture: &mut impl MaskTexture) -> Self {
        let size = SIZE.min(most);
        texture.resize(size);
        Self { size, most, shelves: Vec::new(), top: 0, epoch: Self::next_epoch() }
    }

    #[cfg_attr(any(not(unix), target_vendor = "apple"), expect(dead_code))]
    pub fn epoch(&self) -> u32 {
        self.epoch
    }

    fn next_epoch() -> u32 {
        static LAST: AtomicU32 = AtomicU32::new(0);
        LAST.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn place(&mut self, scene: &mut Scene, texture: &mut impl MaskTexture) {
        if self.size == 0 {
            self.reset(SIZE.min(self.most), texture);
        }
        let (mut resets, mut new) = (0, Vec::new());
        'restart: loop {
            for r in &scene.mask_refs {
                let entry = &mut scene.masks.entries[r.mask as usize];
                if entry.epoch != self.epoch {
                    entry.slots.clear();
                    for (tile, shape) in entry.mask.tiles.iter().enumerate() {
                        let slot = if shape.is_solid() {
                            [0, 0]
                        } else if let Some((shelf, x)) = self.insert(shape) {
                            new.push(New { shelf, x, mask: r.mask, tile });
                            [x as u16, self.shelves[shelf].y as u16]
                        } else if resets < 4 {
                            let size = (self.size << (resets > 0) as u32).min(self.most);
                            self.reset(size, texture);
                            new.clear();
                            resets += 1;
                            continue 'restart;
                        } else {
                            [u16::MAX, u16::MAX]
                        };
                        entry.slots.push(slot);
                    }
                    entry.epoch = self.epoch;
                }
                let [x, y] = entry.slots[r.tile as usize];
                scene.prims[r.prim as usize].uv = [x as f32, y as f32, 0.0, 0.0];
            }
            break;
        }
        self.write(scene, new, texture);
    }

    #[cfg_attr(any(not(unix), target_vendor = "apple"), expect(dead_code))]
    pub fn rest(&mut self, texture: &mut impl MaskTexture) {
        self.reset(0, texture);
    }

    fn reset(&mut self, size: u32, texture: &mut impl MaskTexture) {
        if size != self.size {
            self.size = size;
            texture.resize(size);
        }
        self.shelves.clear();
        self.top = 0;
        self.epoch = Self::next_epoch();
    }

    fn insert(&mut self, tile: &Tile) -> Option<(usize, u32)> {
        let (width, height) = (tile.w as u32, (tile.h as u32).next_multiple_of(4));
        let size = self.size;
        let fits = |shelf: &Shelf| shelf.height == height && shelf.used + width <= size;
        let shelf = match self.shelves.iter().position(fits) {
            Some(shelf) => shelf,
            None if self.top + height <= size && width <= size => {
                self.shelves.push(Shelf { y: self.top, height, used: 0, written: 0 });
                self.top += height;
                self.shelves.len() - 1
            }
            None => return None,
        };
        let x = self.shelves[shelf].used;
        self.shelves[shelf].used += width;
        Some((shelf, x))
    }

    fn write(&mut self, scene: &Scene, mut new: Vec<New>, texture: &mut impl MaskTexture) {
        new.sort_by_key(|new| new.shelf);
        let mut pixels = Vec::new();
        for tiles in new.chunk_by(|a, b| a.shelf == b.shelf) {
            let shelf = &mut self.shelves[tiles[0].shelf];
            let (left, width) = (shelf.written, (shelf.used - shelf.written) as usize);
            pixels.clear();
            pixels.resize(width * shelf.height as usize, 0);
            for new in tiles {
                let mask = &scene.masks.entries[new.mask as usize].mask;
                let tile = &mask.tiles[new.tile];
                let rows = mask.coverage[tile.data as usize..].chunks_exact(tile.w as usize);
                for (row, bytes) in rows.take(tile.h as usize).enumerate() {
                    let start = row * width + (new.x - left) as usize;
                    pixels[start..start + bytes.len()].copy_from_slice(bytes);
                }
            }
            texture.write([left, shelf.y, width as u32, shelf.height], &pixels);
            shelf.written = shelf.used;
        }
    }
}
