use super::contrast_curve::ContrastCurve;
use super::resolver::{Definition, Resolver};
use super::role::{Accent, Part};
use super::tone_search::first_close_or_past_peak_tone;
use super::{Platform, Role, Variant};
use crate::contrast::{foreground_tone, ratio_of_tones};
use crate::dislike::fix_if_disliked;
use crate::math::clamp;

struct TonePair {
    nearer: Role,
    farther: Role,
    delta: f64,
    stay_together: bool,
}

const fn curve(low: f64, normal: f64, medium: f64, high: f64) -> ContrastCurve {
    ContrastCurve::new(low, normal, medium, high)
}

impl Resolver<'_> {
    pub(super) fn define_2021(&self, role: Role) -> Definition {
        if let Some((accent, part)) = role.accent() {
            return self.define_accent_2021(accent, part);
        }
        let contrast_level = self.scheme.contrast_level;
        let palettes = &self.scheme.palettes;
        let highest_surface = self.highest_surface();
        let neutral = |dark, light| Definition::new(palettes.neutral, self.by_mode(dark, light));
        let variant =
            |dark, light| Definition::new(palettes.neutral_variant, self.by_mode(dark, light));
        let surface = |dark: ContrastCurve, light: ContrastCurve| {
            Definition::background(palettes.neutral, self.by_mode(dark, light).at(contrast_level))
        };
        let always = |tone| curve(tone, tone, tone, tone);
        match role {
            Role::Background | Role::Surface => surface(always(6.0), always(98.0)),
            Role::OnBackground => {
                neutral(90.0, 10.0).on(Role::Background, curve(3.0, 3.0, 4.5, 7.0))
            }
            Role::SurfaceDim => surface(always(6.0), curve(87.0, 87.0, 80.0, 75.0)),
            Role::SurfaceBright => surface(curve(24.0, 24.0, 29.0, 34.0), always(98.0)),
            Role::SurfaceContainerLowest => surface(curve(4.0, 4.0, 2.0, 0.0), always(100.0)),
            Role::SurfaceContainerLow => {
                surface(curve(10.0, 10.0, 11.0, 12.0), curve(96.0, 96.0, 96.0, 95.0))
            }
            Role::SurfaceContainer => {
                surface(curve(12.0, 12.0, 16.0, 20.0), curve(94.0, 94.0, 92.0, 90.0))
            }
            Role::SurfaceContainerHigh => {
                surface(curve(17.0, 17.0, 21.0, 25.0), curve(92.0, 92.0, 88.0, 85.0))
            }
            Role::SurfaceContainerHighest => {
                surface(curve(22.0, 22.0, 26.0, 30.0), curve(90.0, 90.0, 84.0, 80.0))
            }
            Role::OnSurface => neutral(90.0, 10.0).on(highest_surface, curve(4.5, 7.0, 11.0, 21.0)),
            Role::SurfaceVariant => {
                Definition::background(palettes.neutral_variant, self.by_mode(30.0, 90.0))
            }
            Role::OnSurfaceVariant => {
                variant(80.0, 30.0).on(highest_surface, curve(3.0, 4.5, 7.0, 11.0))
            }
            Role::Outline => variant(60.0, 50.0).on(highest_surface, curve(1.5, 3.0, 4.5, 7.0)),
            Role::OutlineVariant => {
                variant(30.0, 80.0).on(highest_surface, curve(1.0, 1.0, 3.0, 4.5))
            }
            Role::InverseSurface => surface(always(90.0), always(20.0)),
            Role::InverseOnSurface => {
                neutral(20.0, 95.0).on(Role::InverseSurface, curve(4.5, 7.0, 11.0, 21.0))
            }
            Role::SurfaceTint => Definition::background(palettes.primary, self.by_mode(80.0, 40.0)),
            Role::InversePrimary => Definition::new(palettes.primary, self.by_mode(40.0, 80.0))
                .on(Role::InverseSurface, curve(3.0, 4.5, 7.0, 7.0)),
            _ => neutral(0.0, 0.0),
        }
    }

    fn define_accent_2021(&self, accent: Accent, part: Part) -> Definition {
        let palette = self.palette(accent);
        let highest_surface = self.highest_surface();
        let tone = self.tone_2021(accent, part);
        match part {
            Part::Base => {
                Definition::background(palette, tone).on(highest_surface, curve(3.0, 4.5, 7.0, 7.0))
            }
            Part::Dim => self.define_2025(accent.role(part)),
            Part::On => Definition::new(palette, tone)
                .on(accent.role(Part::Base), curve(4.5, 7.0, 11.0, 21.0)),
            Part::Container | Part::Fixed | Part::FixedDim => {
                Definition::background(palette, tone).on(highest_surface, curve(1.0, 1.0, 3.0, 4.5))
            }
            Part::OnContainer => Definition::new(palette, tone)
                .on(accent.role(Part::Container), curve(3.0, 4.5, 7.0, 11.0)),
            Part::OnFixed | Part::OnFixedVariant => {
                let ratio = match part {
                    Part::OnFixed => curve(4.5, 7.0, 11.0, 21.0),
                    _ => curve(3.0, 4.5, 7.0, 11.0),
                };
                Definition {
                    second_background: Some(accent.role(Part::Fixed)),
                    ..Definition::new(palette, tone).on(accent.role(Part::FixedDim), ratio)
                }
            }
        }
    }

    fn tone_2021(&self, accent: Accent, part: Part) -> f64 {
        let is_faithful = matches!(self.scheme.variant, Variant::Fidelity | Variant::Content);
        if is_faithful && accent != Accent::Error {
            match part {
                Part::Container => return self.faithful_container_tone(accent),
                Part::OnContainer => {
                    return foreground_tone(self.faithful_container_tone(accent), 4.5);
                }
                _ => {}
            }
        }
        if self.scheme.variant == Variant::Monochrome {
            match (accent, part) {
                (Accent::Primary, Part::Base) => return self.by_mode(100.0, 0.0),
                (Accent::Primary, Part::On) => return self.by_mode(10.0, 90.0),
                (Accent::Primary, Part::Container) => return self.by_mode(85.0, 25.0),
                (Accent::Primary, Part::OnContainer) => return self.by_mode(0.0, 100.0),
                (Accent::Secondary, Part::On) => return self.by_mode(10.0, 100.0),
                (Accent::Secondary, Part::Container) => return self.by_mode(30.0, 85.0),
                (Accent::Secondary, Part::OnContainer) => return self.by_mode(90.0, 10.0),
                (Accent::Secondary, Part::Fixed) => return 80.0,
                (Accent::Secondary, Part::FixedDim) => return 70.0,
                (Accent::Secondary, Part::OnFixed) => return 10.0,
                (Accent::Secondary, Part::OnFixedVariant) => return 25.0,
                (Accent::Tertiary, Part::Base) => return self.by_mode(90.0, 25.0),
                (Accent::Tertiary, Part::On) => return self.by_mode(10.0, 90.0),
                (Accent::Tertiary, Part::Container) => return self.by_mode(60.0, 49.0),
                (Accent::Tertiary, Part::OnContainer) => return self.by_mode(0.0, 100.0),
                (Accent::Error, Part::OnContainer) => return self.by_mode(90.0, 10.0),
                (Accent::Primary | Accent::Tertiary, Part::Fixed) => return 40.0,
                (Accent::Primary | Accent::Tertiary, Part::FixedDim) => return 30.0,
                (Accent::Primary | Accent::Tertiary, Part::OnFixed) => return 100.0,
                (Accent::Primary | Accent::Tertiary, Part::OnFixedVariant) => return 90.0,
                _ => {}
            }
        }
        match part {
            Part::Base | Part::Dim => self.by_mode(80.0, 40.0),
            Part::On => self.by_mode(20.0, 100.0),
            Part::Container => self.by_mode(30.0, 90.0),
            Part::OnContainer => self.by_mode(90.0, 30.0),
            Part::Fixed => 90.0,
            Part::FixedDim => 80.0,
            Part::OnFixed => 10.0,
            Part::OnFixedVariant => 30.0,
        }
    }

    fn faithful_container_tone(&self, accent: Accent) -> f64 {
        let palette = self.palette(accent);
        let source_tone = self.scheme.source.tone();
        *self.searches(accent).container.get_or_init(|| match accent {
            Accent::Secondary => {
                let (start, end) = self.by_mode((30.0, 100.0), (90.0, 0.0));
                first_close_or_past_peak_tone(palette.hue(), palette.chroma(), start, end)
            }
            Accent::Tertiary => fix_if_disliked(palette.hct(source_tone)).tone(),
            _ => source_tone,
        })
    }

    fn pair_2021(&self, role: Role) -> Option<TonePair> {
        let (accent, part) = role.accent()?;
        let pair = |nearer, farther, delta, stay_together| TonePair {
            nearer: accent.role(nearer),
            farther: accent.role(farther),
            delta,
            stay_together,
        };
        match part {
            Part::Base | Part::Container => Some(pair(Part::Container, Part::Base, 10.0, false)),
            Part::Fixed | Part::FixedDim => {
                let (nearer, farther) =
                    self.by_mode((Part::FixedDim, Part::Fixed), (Part::Fixed, Part::FixedDim));
                Some(pair(nearer, farther, 10.0, true))
            }
            Part::Dim if self.scheme.platform == Platform::Phone || accent == Accent::Error => {
                let (nearer, farther) =
                    self.by_mode((Part::Base, Part::Dim), (Part::Dim, Part::Base));
                Some(pair(nearer, farther, 5.0, true))
            }
            _ => None,
        }
    }

    pub(super) fn paired_tone_2021(&self, role: Role) -> Option<f64> {
        let pair = self.pair_2021(role)?;
        let nearer = self.define(pair.nearer);
        let farther = self.define(pair.farther);
        let (mut near_tone, mut far_tone) = (nearer.tone, farther.tone);

        let definition = if role == pair.nearer { nearer } else { farther };
        if let Some((background, _)) = definition.contrast {
            let background_tone = self.tone(background);
            let contrast_level = self.scheme.contrast_level;
            let adjust = |tone: &mut f64, definition: Definition| {
                let ratio = definition.contrast.map_or(1.0, |(_, curve)| curve.at(contrast_level));
                if ratio_of_tones(background_tone, *tone) < ratio || contrast_level < 0.0 {
                    *tone = foreground_tone(background_tone, ratio);
                }
            };
            adjust(&mut near_tone, nearer);
            adjust(&mut far_tone, farther);
        }

        let direction = self.by_mode(1.0, -1.0);
        let delta = pair.delta * direction;
        if (far_tone - near_tone) * direction < pair.delta {
            far_tone = clamp(near_tone + delta, 0.0, 100.0);
            if (far_tone - near_tone) * direction < pair.delta {
                near_tone = clamp(far_tone - delta, 0.0, 100.0);
            }
        }

        let is_medium = |tone: f64| (50.0..60.0).contains(&tone);
        let nearest_other = self.by_mode(60.0, 49.0);
        if is_medium(near_tone) || (is_medium(far_tone) && pair.stay_together) {
            near_tone = nearest_other;
            let least = near_tone + delta;
            far_tone = self.by_mode(far_tone.max(least), far_tone.min(least));
        } else if is_medium(far_tone) {
            far_tone = nearest_other;
        }
        Some(if role == pair.nearer { near_tone } else { far_tone })
    }
}
