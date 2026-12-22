const INITIAL_CAPACITY: usize = 256;

const FIBONACCI_MULTIPLIER: u32 = 0x9e3779b9;

pub(super) fn count_pixels(pixels: &[u32]) -> Vec<(u32, u32)> {
    let mut table = Table {
        counts: Vec::with_capacity(INITIAL_CAPACITY),
        slots: vec![0; INITIAL_CAPACITY * 2],
    };
    for &pixel in pixels {
        table.add(pixel);
    }
    table.counts
}

struct Table {
    counts: Vec<(u32, u32)>,
    slots: Vec<u32>,
}

impl Table {
    fn add(&mut self, color: u32) {
        let slot = self.find(color);
        if let Some(index) = self.slots[slot].checked_sub(1) {
            self.counts[index as usize].1 += 1;
            return;
        }
        self.counts.push((color, 1));
        self.slots[slot] = self.counts.len() as u32;
        if self.counts.len() * 2 > self.slots.len() {
            self.grow();
        }
    }

    fn find(&self, color: u32) -> usize {
        let bits = self.slots.len().trailing_zeros();
        let mut slot = (color.wrapping_mul(FIBONACCI_MULTIPLIER) >> (u32::BITS - bits)) as usize;
        while let Some(index) = self.slots[slot].checked_sub(1) {
            if self.counts[index as usize].0 == color {
                break;
            }
            slot = (slot + 1) % self.slots.len();
        }
        slot
    }

    fn grow(&mut self) {
        self.slots = vec![0; self.slots.len() * 2];
        for index in 0..self.counts.len() {
            let slot = self.find(self.counts[index].0);
            self.slots[slot] = index as u32 + 1;
        }
    }
}
