use super::contrast_curve::ContrastCurve;
use super::resolver::{Definition, Resolver, ToneDelta};
use super::role::{Accent, Part};
use super::tone_search::{first_close_tone, highest_tone, lowest_tone};
use super::{Platform, Role, Variant};
use crate::contrast::foreground_tone;
use crate::hct::{is_cyan, is_yellow};
use crate::math::clamp;

pub(super) const RATIO_1_5: ContrastCurve = ContrastCurve::new(1.5, 1.5, 3.0, 5.5);
pub(super) const RATIO_3: ContrastCurve = ContrastCurve::new(3.0, 3.0, 4.5, 7.0);
pub(super) const RATIO_4_5: ContrastCurve = ContrastCurve::new(4.5, 4.5, 7.0, 11.0);
pub(super) const RATIO_6: ContrastCurve = ContrastCurve::new(6.0, 6.0, 7.0, 11.0);
pub(super) const RATIO_7: ContrastCurve = ContrastCurve::new(7.0, 7.0, 11.0, 21.0);
pub(super) const RATIO_9: ContrastCurve = ContrastCurve::new(9.0, 9.0, 11.0, 21.0);
pub(super) const RATIO_11: ContrastCurve = ContrastCurve::new(11.0, 11.0, 21.0, 21.0);

impl Resolver<'_> {
    pub(super) fn define_2025(&self, role: Role) -> Definition {
        if let Some((accent, part)) = role.accent() {
            return self.define_accent_2025(accent, part);
        }
        let is_phone = self.scheme.platform == Platform::Phone;
        let is_dark = self.scheme.is_dark;
        let variant = self.scheme.variant;
        let palettes = &self.scheme.palettes;
        let neutral = palettes.neutral;
        let is_yellow = is_yellow(neutral.hue());

        let surface = |watch, dark, [yellow, vibrant, other]: [f64; 3]| {
            let tone = match variant {
                _ if !is_phone => watch,
                _ if is_dark => dark,
                _ if is_yellow => yellow,
                Variant::Vibrant => vibrant,
                _ => other,
            };
            Definition::background(neutral, tone)
        };
        let multiplier = |neutral, tonal_spot, expressive_yellow, expressive, vibrant| match variant
        {
            Variant::Neutral => neutral,
            Variant::TonalSpot => tonal_spot,
            Variant::Expressive if is_yellow => expressive_yellow,
            Variant::Expressive => expressive,
            Variant::Vibrant => vibrant,
            _ => 1.0,
        };
        let multiply = |definition, is_multiplied, chroma_multiplier| {
            if is_multiplied { Definition { chroma_multiplier, ..definition } } else { definition }
        };
        let foreground = |phone: ContrastCurve, watch: ContrastCurve| {
            let background = self.text_background();
            let palette = if is_phone { neutral } else { palettes.neutral_variant };
            let definition = Definition::new(palette, self.tone(background))
                .on(background, if is_phone { phone } else { watch });
            let yellow = self.by_mode(3.0, 2.3);
            multiply(definition, is_phone, multiplier(2.2, 1.7, yellow, 1.6, 1.0))
        };
        match role {
            Role::Background | Role::Surface => surface(0.0, 4.0, [99.0, 97.0, 98.0]),
            Role::SurfaceDim => multiply(
                surface(4.0, 4.0, [90.0, 85.0, 87.0]),
                is_phone && !is_dark,
                multiplier(2.5, 1.7, 2.7, 1.75, 1.36),
            ),
            Role::SurfaceBright => multiply(
                surface(18.0, 18.0, [99.0, 97.0, 98.0]),
                !is_phone || is_dark,
                multiplier(2.5, 1.7, 2.7, 1.75, 1.36),
            ),
            Role::SurfaceContainerLowest => surface(0.0, 0.0, [100.0; 3]),
            Role::SurfaceContainerLow => multiply(
                surface(15.0, 6.0, [98.0, 95.0, 96.0]),
                is_phone,
                multiplier(1.3, 1.25, 1.3, 1.15, 1.08),
            ),
            Role::SurfaceContainer => multiply(
                surface(20.0, 9.0, [96.0, 92.0, 94.0]),
                is_phone,
                multiplier(1.6, 1.4, 1.6, 1.3, 1.15),
            ),
            Role::SurfaceContainerHigh => multiply(
                surface(25.0, 12.0, [94.0, 90.0, 92.0]),
                is_phone,
                multiplier(1.9, 1.5, 1.95, 1.45, 1.22),
            ),
            Role::SurfaceContainerHighest | Role::SurfaceVariant => multiply(
                surface(15.0, 15.0, [92.0, 88.0, 90.0]),
                true,
                multiplier(2.2, 1.7, 2.3, 1.6, 1.29),
            ),
            Role::OnSurface => {
                let curve = self.by_mode(RATIO_11, RATIO_9);
                let on_surface = foreground(curve, ContrastCurve::new(4.5, 9.0, 11.0, 21.0));
                let tone = if is_phone && variant == Variant::Vibrant {
                    highest_tone(neutral.hue(), neutral.chroma() * 1.1)
                } else {
                    on_surface.tone
                };
                Definition { palette: neutral, tone, ..on_surface }
            }
            Role::OnBackground => {
                let tone = if is_phone { self.tone(Role::OnSurface) } else { 100.0 };
                Definition { tone, ..self.define_2025(Role::OnSurface) }
            }
            Role::OnSurfaceVariant => {
                let curve = self.by_mode(RATIO_6, RATIO_4_5);
                foreground(curve, ContrastCurve::new(3.0, 7.0, 7.0, 11.0))
            }
            Role::Outline => foreground(RATIO_3, ContrastCurve::new(1.5, 4.5, 4.5, 7.0)),
            Role::OutlineVariant => foreground(RATIO_1_5, ContrastCurve::new(1.0, 3.0, 3.0, 4.5)),
            Role::InverseSurface => surface(98.0, 98.0, [4.0; 3]),
            Role::InverseOnSurface => Definition::new(neutral, self.tone(Role::InverseSurface))
                .on(Role::InverseSurface, RATIO_7),
            Role::SurfaceTint => self.define_accent_2025(Accent::Primary, Part::Base),
            Role::InversePrimary => {
                Definition::new(palettes.primary, self.highest_tone(Accent::Primary, 0.0, 100.0))
                    .on(Role::InverseSurface, if is_phone { RATIO_6 } else { RATIO_7 })
            }
            _ => Definition::new(neutral, 0.0),
        }
    }

    fn define_accent_2025(&self, accent: Accent, part: Part) -> Definition {
        let palette = self.palette(accent);
        let is_phone = self.scheme.platform == Platform::Phone;
        let text_background = self.text_background();
        let always = |ratio| ContrastCurve::new(ratio, ratio, ratio, ratio);
        let on_surface = |definition: Definition, watch: ContrastCurve| match is_phone {
            true if self.scheme.contrast_level > 0.0 => definition.on(text_background, RATIO_1_5),
            true => definition,
            false => definition.on(text_background, watch),
        };
        let foreground = |on: Part, phone: ContrastCurve, watch: ContrastCurve| {
            let background = accent.role(on);
            Definition::new(palette, self.tone(background))
                .on(background, if is_phone { phone } else { watch })
        };
        let on_fixed = |phone: ContrastCurve, watch: ContrastCurve| Definition {
            second_background: (!is_phone).then(|| accent.role(Part::Fixed)),
            ..foreground(Part::FixedDim, phone, watch)
        };
        match part {
            Part::Base => {
                let curve = match accent {
                    _ if is_phone => RATIO_4_5,
                    Accent::Error => ContrastCurve::new(3.0, 7.0, 7.0, 7.0),
                    _ => RATIO_7,
                };
                let delta = ToneDelta::AtLeast(self.by_mode(5.0, -5.0));
                Definition {
                    delta: is_phone.then(|| (accent.role(Part::Container), delta)),
                    ..Definition::background(palette, self.base_tone_2025(accent))
                        .on(text_background, curve)
                }
            }
            Part::Dim => Definition {
                delta: (is_phone || accent == Accent::Error)
                    .then(|| (accent.role(Part::Base), ToneDelta::AtLeast(-5.0))),
                ..Definition::background(palette, self.dim_tone_2025(accent)).on(
                    Role::SurfaceContainerHigh,
                    if is_phone || accent == Accent::Error { RATIO_4_5 } else { always(4.5) },
                )
            },
            Part::On => {
                let on = if is_phone { Part::Base } else { Part::Dim };
                let watch = match accent {
                    Accent::Error => ContrastCurve::new(4.5, 7.0, 11.0, 21.0),
                    _ => RATIO_7,
                };
                foreground(on, RATIO_6, watch)
            }
            Part::Container => {
                let tone = self.container_tone_2025(accent, self.scheme.is_dark);
                let definition = Definition::background(palette, tone);
                Definition {
                    delta: (!is_phone && accent != Accent::Tertiary)
                        .then(|| (accent.role(Part::Dim), ToneDelta::AtLeast(-10.0))),
                    ..on_surface(definition, ContrastCurve::new(1.0, 1.0, 3.0, 4.5))
                }
            }
            Part::OnContainer => {
                let phone = if accent == Accent::Error { RATIO_4_5 } else { RATIO_6 };
                foreground(Part::Container, phone, ContrastCurve::new(3.0, 7.0, 7.0, 11.0))
            }
            Part::Fixed => {
                let tone = if is_phone {
                    self.container_tone_2025(accent, false)
                } else {
                    self.base_tone_2025(accent)
                };
                on_surface(Definition::background(palette, tone), always(7.0))
            }
            Part::FixedDim if is_phone => {
                let fixed = accent.role(Part::Fixed);
                Definition {
                    delta: Some((fixed, ToneDelta::Exactly(-5.0))),
                    ..Definition::background(palette, self.tone(fixed))
                }
            }
            Part::FixedDim => Definition::background(palette, self.dim_tone_2025(accent))
                .on(text_background, always(4.5)),
            Part::OnFixed => on_fixed(RATIO_7, ContrastCurve::new(4.5, 7.0, 11.0, 21.0)),
            Part::OnFixedVariant => {
                let definition = on_fixed(RATIO_4_5, ContrastCurve::new(3.0, 4.5, 7.0, 11.0));
                Definition { tone: if is_phone { definition.tone } else { 30.0 }, ..definition }
            }
        }
    }

    fn text_background(&self) -> Role {
        match self.scheme.platform {
            Platform::Phone => self.highest_surface(),
            Platform::Watch => Role::SurfaceContainerHigh,
        }
    }

    fn base_tone_2025(&self, accent: Accent) -> f64 {
        let variant = self.scheme.variant;
        let hue = self.palette(accent).hue();
        let highest = |upper| self.highest_tone(accent, 0.0, upper);
        if self.scheme.platform == Platform::Watch {
            return match (accent, variant) {
                (Accent::Primary | Accent::Secondary, Variant::Neutral) => 90.0,
                _ => self.main_tone(accent),
            };
        }
        match (accent, variant, self.scheme.is_dark) {
            (Accent::Primary, Variant::Neutral, is_dark) => {
                if is_dark {
                    80.0
                } else {
                    40.0
                }
            }
            (Accent::Primary | Accent::Secondary, Variant::TonalSpot, true) => 80.0,
            (Accent::Primary, Variant::TonalSpot, false) => highest(100.0),
            (Accent::Primary, Variant::Expressive, false) => {
                highest(if is_yellow(hue) { 25.0 } else { 98.0 })
            }
            (Accent::Primary, ..) => highest(if is_cyan(hue) { 88.0 } else { 98.0 }),
            (Accent::Secondary, Variant::Neutral, true) => self.lowest_tone(accent, 0.0, 98.0),
            (Accent::Secondary, Variant::Vibrant, is_dark) => {
                highest(if is_dark { 90.0 } else { 98.0 })
            }
            (Accent::Secondary, Variant::Expressive, true) => 80.0,
            (Accent::Secondary, ..) => highest(100.0),
            (Accent::Tertiary, Variant::Expressive | Variant::Vibrant, _) if is_cyan(hue) => {
                highest(88.0)
            }
            (Accent::Tertiary, _, is_dark) => highest(if is_dark { 98.0 } else { 100.0 }),
            (Accent::Error, _, true) => self.lowest_tone(accent, 0.0, 98.0),
            (Accent::Error, _, false) => highest(100.0),
        }
    }

    fn dim_tone_2025(&self, accent: Accent) -> f64 {
        let is_watch = self.scheme.platform == Platform::Watch;
        match (accent, self.scheme.variant) {
            (Accent::Error, _) => self.lowest_tone(accent, 0.0, 100.0),
            (Accent::Primary | Accent::Secondary, Variant::Neutral) => 85.0,
            _ if is_watch => self.dim_tone(accent),
            (Accent::Secondary, _) | (_, Variant::TonalSpot) => {
                self.highest_tone(accent, 0.0, 90.0)
            }
            _ => self.highest_tone(accent, 0.0, 100.0),
        }
    }

    fn container_tone_2025(&self, accent: Accent, is_dark: bool) -> f64 {
        let is_cyan = is_cyan(self.palette(accent).hue());
        let highest = |lower, upper| self.highest_tone(accent, lower, upper);
        let lowest = |lower, upper| self.lowest_tone(accent, lower, upper);
        if self.scheme.platform == Platform::Watch {
            return if accent == Accent::Tertiary { self.container_tone(accent) } else { 30.0 };
        }
        match (accent, self.scheme.variant, is_dark) {
            (Accent::Primary, Variant::Neutral, true) => 30.0,
            (Accent::Primary, Variant::Neutral, false) => 90.0,
            (Accent::Primary, Variant::TonalSpot, true) => lowest(35.0, 93.0),
            (Accent::Primary, Variant::TonalSpot, false) => highest(0.0, 90.0),
            (Accent::Primary, Variant::Expressive, true) => lowest(30.0, 93.0),
            (Accent::Primary, Variant::Expressive, false) => {
                highest(78.0, if is_cyan { 88.0 } else { 90.0 })
            }
            (Accent::Primary, _, true) => lowest(66.0, 93.0),
            (Accent::Primary, _, false) => highest(66.0, if is_cyan { 88.0 } else { 93.0 }),
            (Accent::Secondary, Variant::Vibrant, true) => lowest(30.0, 40.0),
            (Accent::Secondary, Variant::Vibrant, false) => highest(84.0, 90.0),
            (Accent::Secondary, Variant::Expressive, true) => 15.0,
            (Accent::Secondary, Variant::Expressive, false) => highest(90.0, 95.0),
            (Accent::Secondary, _, true) => 25.0,
            (Accent::Secondary, _, false) => 90.0,
            (Accent::Tertiary, Variant::Expressive, _) if is_cyan => highest(75.0, 88.0),
            (Accent::Tertiary, Variant::Expressive, true) => highest(75.0, 93.0),
            (Accent::Tertiary, Variant::Expressive, false) => highest(75.0, 100.0),
            (Accent::Tertiary, _, true) => highest(0.0, 93.0),
            (Accent::Tertiary, Variant::Neutral, false) => highest(0.0, 96.0),
            (Accent::Tertiary, Variant::TonalSpot, false) => highest(0.0, 100.0),
            (Accent::Tertiary, _, false) => highest(72.0, 100.0),
            (Accent::Error, _, true) => lowest(30.0, 93.0),
            (Accent::Error, _, false) => highest(0.0, 90.0),
        }
    }

    pub(super) fn highest_tone(&self, accent: Accent, lower: f64, upper: f64) -> f64 {
        let palette = self.palette(accent);
        let search = || highest_tone(palette.hue(), palette.chroma());
        clamp(*self.searches(accent).highest.get_or_init(search), lower, upper)
    }

    pub(super) fn lowest_tone(&self, accent: Accent, lower: f64, upper: f64) -> f64 {
        let palette = self.palette(accent);
        let search = || lowest_tone(palette.hue(), palette.chroma());
        clamp(*self.searches(accent).lowest.get_or_init(search), lower, upper)
    }

    fn main_tone(&self, accent: Accent) -> f64 {
        *self.searches(accent).main.get_or_init(|| {
            let palette = self.palette(accent);
            let limit = foreground_tone(25.0, 7.0);
            let (start, end) = match accent {
                Accent::Error => (limit, 100.0),
                _ => (self.upper_limit(accent), limit),
            };
            first_close_tone(palette.hue(), palette.chroma(), start, end)
        })
    }

    fn dim_tone(&self, accent: Accent) -> f64 {
        *self.searches(accent).dim.get_or_init(|| {
            let palette = self.palette(accent);
            let start = (self.main_tone(accent) - 5.0).min(self.upper_limit(accent));
            first_close_tone(palette.hue(), palette.chroma(), start, foreground_tone(25.0, 4.5))
        })
    }

    fn container_tone(&self, accent: Accent) -> f64 {
        *self.searches(accent).container.get_or_init(|| {
            let palette = self.palette(accent);
            let start = (self.dim_tone(accent) - 5.0).min(self.upper_limit(accent));
            first_close_tone(palette.hue(), palette.chroma(), start, foreground_tone(0.0, 7.0))
        })
    }

    fn upper_limit(&self, accent: Accent) -> f64 {
        match (accent, self.scheme.variant) {
            (Accent::Secondary, _) | (_, Variant::TonalSpot) => 90.0,
            _ => 100.0,
        }
    }
}
