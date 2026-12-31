/// An sRGB color with components from 0.0 to 1.0. The alpha component is not multiplied into the
/// others.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    /// Red.
    pub r: f32,
    /// Green.
    pub g: f32,
    /// Blue.
    pub b: f32,
    /// The opacity: 0.0 is invisible, 1.0 covers everything behind.
    pub a: f32,
}

impl Color {
    /// Fully transparent black.
    pub const TRANSPARENT: Self = Self::new(0.0, 0.0, 0.0, 0.0);
    /// Opaque black.
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);
    /// Opaque white.
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);

    /// Creates a color from its components.
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Creates a color from a number such as `0xff6750a4`.
    pub const fn argb(value: u32) -> Self {
        const fn channel(value: u32, shift: u32) -> f32 {
            ((value >> shift) & 0xff) as f32 / 255.0
        }
        Self::new(channel(value, 16), channel(value, 8), channel(value, 0), channel(value, 24))
    }

    /// Creates an opaque color from a number such as `0x6750a4`.
    pub const fn rgb(value: u32) -> Self {
        Self::argb(value | 0xff00_0000)
    }

    /// Returns the color as a number such as `0xff6750a4`.
    pub fn to_argb(self) -> u32 {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        byte(self.a) << 24 | byte(self.r) << 16 | byte(self.g) << 8 | byte(self.b)
    }

    pub(crate) fn to_rgba8(self) -> u32 {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        byte(self.r) | byte(self.g) << 8 | byte(self.b) << 16 | byte(self.a) << 24
    }

    /// Returns the color with another opacity.
    pub const fn with_alpha(self, alpha: f32) -> Self {
        Self::new(self.r, self.g, self.b, alpha)
    }

    /// Returns the color with its opacity multiplied by `factor`.
    pub fn fade(self, factor: f32) -> Self {
        self.with_alpha(self.a * factor)
    }

    /// Returns what is seen if this color lies on `background`.
    pub fn over(self, background: Self) -> Self {
        let a = self.a + background.a * (1.0 - self.a);
        if a == 0.0 {
            return Self::TRANSPARENT;
        }
        let mix = |f: f32, b: f32| (f * self.a + b * background.a * (1.0 - self.a)) / a;
        Self::new(
            mix(self.r, background.r),
            mix(self.g, background.g),
            mix(self.b, background.b),
            a,
        )
    }

    /// Returns the relative luminance from 0.0 (black) to 1.0 (white), as WCAG defines it.
    pub fn luminance(self) -> f32 {
        0.2126 * to_linear(self.r) + 0.7152 * to_linear(self.g) + 0.0722 * to_linear(self.b)
    }

    /// Returns a color between both, mixed in Oklab. A `t` of 0.0 gives this one, 1.0 gives
    /// `other`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        if t == 0.0 {
            return self;
        }
        if t == 1.0 {
            return other;
        }
        let (a, b) = (self.to_oklab(), other.to_oklab());
        Self::from_oklab(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
    }

    /// Returns lightness, a and b in Oklab, and the opacity.
    pub fn to_oklab(self) -> [f32; 4] {
        let (r, g, b) = (to_linear(self.r), to_linear(self.g), to_linear(self.b));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
            self.a,
        ]
    }

    /// Creates a color from lightness, a and b in Oklab, and the opacity. Colors outside of sRGB
    /// are clipped.
    pub fn from_oklab([lab_l, lab_a, lab_b, alpha]: [f32; 4]) -> Self {
        let l = (lab_l + 0.396_337_78 * lab_a + 0.215_803_76 * lab_b).powi(3);
        let m = (lab_l - 0.105_561_346 * lab_a - 0.063_854_17 * lab_b).powi(3);
        let s = (lab_l - 0.089_484_18 * lab_a - 1.291_485_5 * lab_b).powi(3);
        Self::new(
            to_gamma(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
            to_gamma(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
            to_gamma(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
            alpha.clamp(0.0, 1.0),
        )
    }
}

impl From<u32> for Color {
    fn from(argb: u32) -> Self {
        Self::argb(argb)
    }
}

fn to_linear(v: f32) -> f32 {
    if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn to_gamma(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}
