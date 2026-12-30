use material3::dynamic_color::{
    CorePalettes, DynamicScheme, Hct, Platform, SpecVersion, TonalPalette,
    Variant,
};
use material3::prelude::*;

const FONT: &str = "Google Sans Flex";
const TEAL: Color = Color::rgb(0x00897e);
const ROSE: Color = Color::rgb(0xc4326b);
const PASTEL_HUES: [f64; 5] = [195.0, 355.0, 295.0, 262.0, 40.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Bento,
    Pixel,
    Classic,
}

impl Look {
    pub const ALL: [Self; 3] = [Self::Bento, Self::Pixel, Self::Classic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bento => "Bento",
            Self::Pixel => "Pixel",
            Self::Classic => "Classic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub name: &'static str,
    pub seed: Color,
    pub bright: Color,
    pub deep: Color,
}

impl Accent {
    const fn new(
        name: &'static str,
        seed: u32,
        bright: u32,
        deep: u32,
    ) -> Self {
        let [seed, bright, deep] =
            [Color::rgb(seed), Color::rgb(bright), Color::rgb(deep)];
        Self { name, seed, bright, deep }
    }
}

pub const ACCENTS: [Accent; 6] = [
    Accent::new("Iris", 0x5646d6, 0xc6f24d, 0x2a1361),
    Accent::new("Ocean", 0x1e63d0, 0x9adcff, 0x10264f),
    Accent::new("Teal", 0x00897e, 0xffd36b, 0x0b3b36),
    Accent::new("Rose", 0xc4326b, 0xffc2d6, 0x43102f),
    Accent::new("Ember", 0xb3491e, 0xffb68f, 0x3d160d),
    Accent::new("Forest", 0x2e7d32, 0xc3ee8b, 0x12351b),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub container: Color,
    pub content: Color,
}

impl Tone {
    pub const fn new(container: Color, content: Color) -> Self {
        Self { container, content }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub look: Look,
    pub stage: Tone,
    pub bright: Tone,
    pub pastels: [Tone; 5],
    colors: ColorScheme,
}

impl Style {
    pub fn new(look: Look, accent: Accent, is_dark: bool) -> Self {
        let pastels = PASTEL_HUES.map(|hue| {
            let palette = TonalPalette::from_hue_chroma(hue, 36.0);
            let [container, content] =
                if is_dark { [20.0, 90.0] } else { [91.0, 26.0] };
            let [container, content] = [container, content]
                .map(|tone| Color::argb(palette.tone(tone)));
            Tone::new(container, content)
        });
        let ink = TonalPalette::from_argb(accent.bright.to_argb()).tone(12.0);
        let bright = Tone::new(accent.bright, Color::argb(ink));
        let scheme = scheme(accent.seed, is_dark);
        let (stage, colors) = match look {
            Look::Bento => {
                let content = Color::rgb(0xf3eeff);
                let stage = Tone::new(accent.deep, content);
                (stage, paper(scheme, stage, bright, pastels[2], is_dark))
            }
            Look::Pixel | Look::Classic => {
                let container = scheme.primary_container;
                (Tone::new(container, scheme.on_primary_container), scheme)
            }
        };
        let bright = match look {
            Look::Bento => bright,
            _ => Tone::new(colors.primary, colors.on_primary),
        };
        Self { look, stage, bright, pastels, colors }
    }

    pub fn of(ui: &Ui<'_>) -> Self {
        *ui.local::<Self>().expect("the gallery provides a style")
    }

    pub fn theme(&self) -> Theme {
        let typography = Typography::default().map(expressive);
        let typography = match self.look {
            Look::Classic => typography,
            _ => typography.with_family(FONT),
        };
        Theme::new(self.colors).typography(typography)
    }

    pub fn tinted(&self, theme: &Theme, content: Color) -> Theme {
        let soft = content.fade(0.18);
        let ground = self.colors.surface;
        theme.clone().colors(ColorScheme {
            primary: content,
            on_primary: ground,
            secondary: content,
            on_secondary: ground,
            secondary_container: soft,
            on_secondary_container: content,
            surface_container_highest: soft,
            on_surface: content,
            on_surface_variant: content,
            outline: content.fade(0.6),
            ..self.colors
        })
    }

    pub fn card(&self) -> Tone {
        let c = &self.colors;
        Tone::new(c.surface_container_high, c.on_surface)
    }

    pub fn row(&self, index: usize, count: usize) -> Corners {
        let (outer, inner) = match self.look {
            Look::Bento => (22.0, 8.0),
            Look::Pixel => (28.0, 6.0),
            Look::Classic => (24.0, 4.0),
        };
        let end = |is_end| Corners::all(if is_end { outer } else { inner });
        Corners::ends(end(index == 0), end(index + 1 == count))
    }
}

fn expressive(style: TextStyle) -> TextStyle {
    if style.size < 22.0 {
        return style;
    }
    let tracking = style.size * -0.02;
    TextStyle { weight: style.weight.max(700.0), tracking, ..style }
}

fn scheme(seed: Color, is_dark: bool) -> ColorScheme {
    let source = Hct::from_argb(seed.to_argb());
    let [primary, secondary, tertiary] = [seed, TEAL, ROSE]
        .map(|color| TonalPalette::from_argb(color.to_argb()));
    let palettes = CorePalettes {
        primary,
        secondary,
        tertiary,
        neutral: TonalPalette::from_hue_chroma(source.hue(), 6.0),
        neutral_variant: TonalPalette::from_hue_chroma(source.hue(), 10.0),
        error: TonalPalette::from_hue_chroma(25.0, 84.0),
    };
    ColorScheme::dynamic(&DynamicScheme::from_palettes(
        palettes,
        source,
        Variant::TonalSpot,
        is_dark,
        0.0,
        Platform::Phone,
        SpecVersion::Spec2025,
    ))
}

fn paper(
    base: ColorScheme,
    stage: Tone,
    bright: Tone,
    pastel: Tone,
    is_dark: bool,
) -> ColorScheme {
    let (hue, chroma) = if is_dark { (295.0, 5.0) } else { (110.0, 2.5) };
    let palette = TonalPalette::from_hue_chroma(hue, chroma);
    let tone = |light: f64, dark: f64| {
        Color::argb(palette.tone(if is_dark { dark } else { light }))
    };
    let [ground, low, card, high] =
        [tone(97.0, 4.0), tone(95.0, 8.0), tone(92.5, 11.0), tone(88.0, 17.0)];
    let primary = if is_dark { bright } else { stage };
    ColorScheme {
        primary: primary.container,
        on_primary: primary.content,
        primary_container: bright.container,
        on_primary_container: bright.content,
        secondary: primary.container,
        on_secondary: primary.content,
        secondary_container: pastel.container,
        on_secondary_container: pastel.content,
        background: ground,
        on_background: tone(9.0, 93.0),
        surface: ground,
        on_surface: tone(9.0, 93.0),
        on_surface_variant: tone(36.0, 69.0),
        surface_dim: high,
        surface_bright: low,
        surface_container_lowest: ground,
        surface_container_low: low,
        surface_container: card,
        surface_container_high: card,
        surface_container_highest: high,
        inverse_surface: primary.container,
        inverse_on_surface: primary.content,
        outline: tone(52.0, 52.0),
        outline_variant: tone(80.0, 28.0),
        ..base
    }
}
