use std::sync::OnceLock;

use material3::prelude::*;

pub const NAMES: [&str; 8] =
    ["Dawn", "Noon", "Sunset", "Night", "Desert", "Mist", "Winter", "Autumn"];

const PALETTES: [[u32; 5]; NAMES.len()] = [
    [0x2b_3a67, 0xf6_a6b2, 0xff_f1c9, 0x8d_7ba8, 0x2a_2440],
    [0x4a_9fe0, 0xd8_f0ff, 0xff_ffff, 0x9f_c3c9, 0x1f_5b4a],
    [0x5b_2a86, 0xff_8c5a, 0xff_e08a, 0xb3_5f72, 0x2c_1436],
    [0x0b_1030, 0x34_507a, 0xf4_f1de, 0x2f_4a6b, 0x07_0b18],
    [0xf2_b36b, 0xfd_e7c0, 0xff_ffff, 0xe0_9a5c, 0x7a_3b1d],
    [0xa9_c6b8, 0xee_f5ec, 0xff_ffff, 0x9d_bfae, 0x16_392c],
    [0x7f_b2d9, 0xf5_fbff, 0xff_ffff, 0xc3_d9e8, 0x3a_5f7d],
    [0x6f_a3c4, 0xfd_e3c8, 0xff_f3d6, 0xd9_9a5b, 0x6b_2618],
];

const WIDTH: usize = 720;
const HEIGHT: usize = 480;
const MOUNTAINS: usize = 5;
const SHORE: f32 = 0.74;

static PAINTED: [OnceLock<Image>; NAMES.len()] =
    [const { OnceLock::new() }; NAMES.len()];

pub fn landscape(number: usize) -> Image {
    PAINTED[number].get_or_init(|| paint(number)).clone()
}

#[track_caller]
pub fn picture(ui: &mut Ui<'_>, number: usize, modifier: Modifier) {
    ui.component(|ui| {
        let number = number % NAMES.len();
        let painted = PAINTED[number].get().cloned();
        match painted
            .or_else(|| ui.load(number, move || landscape(number)).get())
        {
            Some(image) => {
                let picture =
                    Picture::new(image).label(NAMES[number]).fit(Fit::Cover);
                picture.modifier(modifier).show(ui);
            }
            None => {
                let color = ui.colors().surface_container_highest;
                ui.space(modifier.background(color, Shape::RECT));
            }
        }
    });
}

fn paint(number: usize) -> Image {
    let [top, bottom, sun, far, near] = PALETTES[number].map(Color::rgb);
    let seed = number as f32 * 2.4 + 1.0;
    let (sun_x, sun_y) = (0.5 + 0.3 * seed.sin(), 0.26);
    let ridges: Vec<_> =
        (0..WIDTH).map(|x| ridges(x as f32 / WIDTH as f32, seed)).collect();
    let color = |column: usize, y: f32| {
        let x = column as f32 / WIDTH as f32;
        let distance =
            ((x - sun_x) * WIDTH as f32 / HEIGHT as f32).hypot(y - sun_y);
        let disc = ((0.06 - distance) * HEIGHT as f32).clamp(0.0, 1.0);
        let light = disc.max((-distance * 6.0).exp() * 0.7);
        let mut color = top.lerp(bottom, (y / 0.6).min(1.0)).lerp(sun, light);
        for (i, ridge) in ridges[column].into_iter().enumerate() {
            let near = far.lerp(near, i as f32 / (MOUNTAINS - 1) as f32);
            let hazy = near.lerp(bottom, ((y - ridge) * 1.4).clamp(0.0, 0.4));
            color =
                color.lerp(hazy, ((y - ridge) * HEIGHT as f32).clamp(0.0, 1.0));
        }
        color
    };
    let pixels = (0..WIDTH * HEIGHT).flat_map(|i| {
        let (column, y) = (i % WIDTH, (i / WIDTH) as f32 / HEIGHT as f32);
        let color = if y < SHORE {
            color(column, y)
        } else {
            let depth = y - SHORE;
            let wave = (depth * depth * 900.0 + column as f32 * 0.02).sin()
                * depth
                * 0.1;
            color(column, SHORE - depth * 1.6 + wave).lerp(top, 0.15 + depth)
        };
        let [a, r, g, b] = color.to_argb().to_be_bytes();
        [r, g, b, a]
    });
    Image::from_rgba8(WIDTH as u32, HEIGHT as u32, pixels.collect())
        .expect("the size is right")
}

fn ridges(x: f32, seed: f32) -> [f32; MOUNTAINS] {
    std::array::from_fn(|i| {
        let depth = i as f32 / (MOUNTAINS - 1) as f32;
        let (mut ridge, mut size) = (0.42 + 0.34 * depth, 0.16 - 0.08 * depth);
        let mut frequency = 3.0 + 1.5 * depth;
        for octave in 0..5 {
            let phase = seed * (i * 7 + octave * 3 + 1) as f32;
            ridge -= size * (1.0 - (x * frequency + phase).sin().abs() * 1.6);
            size *= 0.42;
            frequency *= 2.3;
        }
        ridge
    })
}
