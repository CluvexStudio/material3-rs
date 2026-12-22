use std::cell::OnceCell;

use super::contrast_curve::ContrastCurve;
use super::role::{Accent, Part};
use super::tone_search::ToneSearches;
use super::{DynamicScheme, Platform, Role, SpecVersion};
use crate::TonalPalette;
use crate::contrast::{darker, foreground_tone, lighter, prefers_light_foreground, ratio_of_tones};
use crate::math::clamp;

#[derive(Clone, Copy, Debug)]
pub(super) struct Definition {
    pub palette: TonalPalette,
    pub chroma_multiplier: f64,
    pub tone: f64,
    pub is_background: bool,
    pub contrast: Option<(Role, ContrastCurve)>,
    pub second_background: Option<Role>,
    pub delta: Option<(Role, ToneDelta)>,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum ToneDelta {
    Exactly(f64),
    AtLeast(f64),
}

impl Definition {
    pub(super) const fn new(palette: TonalPalette, tone: f64) -> Self {
        Self {
            palette,
            chroma_multiplier: 1.0,
            tone,
            is_background: false,
            contrast: None,
            second_background: None,
            delta: None,
        }
    }

    pub(super) const fn background(palette: TonalPalette, tone: f64) -> Self {
        Self { is_background: true, ..Self::new(palette, tone) }
    }

    pub(super) const fn on(self, background: Role, ratio: ContrastCurve) -> Self {
        Self { contrast: Some((background, ratio)), ..self }
    }
}

impl ToneDelta {
    fn apply(self, tone: f64, other_tone: f64) -> f64 {
        match self {
            Self::Exactly(delta) => clamp(other_tone + delta, 0.0, 100.0),
            Self::AtLeast(delta) if delta > 0.0 => clamp(tone, other_tone + delta, 100.0),
            Self::AtLeast(delta) => clamp(tone, 0.0, other_tone + delta),
        }
    }
}

pub(super) struct Resolver<'a> {
    pub scheme: &'a DynamicScheme,
    targets: [OnceCell<Target>; Role::ALL.len()],
    searches: [ToneSearches; Accent::ALL.len()],
}

#[derive(Clone, Copy, PartialEq)]
struct Target {
    palette: TonalPalette,
    tone: f64,
}

impl<'a> Resolver<'a> {
    pub(super) fn new(scheme: &'a DynamicScheme) -> Self {
        Self { scheme, targets: [const { OnceCell::new() }; _], searches: Default::default() }
    }

    pub(super) fn colors(&self) -> [u32; Role::ALL.len()] {
        let mut colors = [0; _];
        for (i, &role) in Role::ALL.iter().enumerate().skip(Role::KEY_COLORS) {
            let target = self.target(role);
            let same = (Role::KEY_COLORS..i).find(|&other| self.target(Role::ALL[other]) == target);
            colors[i] =
                same.map_or_else(|| target.palette.tone(target.tone), |other| colors[other]);
        }
        colors
    }

    pub(super) fn tone(&self, role: Role) -> f64 {
        self.target(role).tone
    }

    pub(super) fn by_mode<T>(&self, dark: T, light: T) -> T {
        if self.scheme.is_dark { dark } else { light }
    }

    pub(super) fn highest_surface(&self) -> Role {
        self.by_mode(Role::SurfaceBright, Role::SurfaceDim)
    }

    pub(super) fn palette(&self, accent: Accent) -> TonalPalette {
        let palettes = &self.scheme.palettes;
        match accent {
            Accent::Primary => palettes.primary,
            Accent::Secondary => palettes.secondary,
            Accent::Tertiary => palettes.tertiary,
            Accent::Error => palettes.error,
        }
    }

    pub(super) fn searches(&self, accent: Accent) -> &ToneSearches {
        &self.searches[accent as usize]
    }

    pub(super) fn define(&self, role: Role) -> Definition {
        match self.scheme.spec_version {
            SpecVersion::Spec2021 => self.define_2021(role),
            SpecVersion::Spec2025 => self.define_2025(role),
            SpecVersion::Spec2026 => self.define_2026(role),
        }
    }

    fn target(&self, role: Role) -> Target {
        *self.targets[role as usize].get_or_init(|| {
            let definition = self.define(role);
            let palette = definition.palette;
            let chroma = palette.chroma() * definition.chroma_multiplier;
            Target {
                palette: TonalPalette::from_hue_chroma(palette.hue(), chroma),
                tone: self.adjusted_tone(role, definition),
            }
        })
    }

    fn adjusted_tone(&self, role: Role, definition: Definition) -> f64 {
        let DynamicScheme { contrast_level, spec_version, platform, .. } = *self.scheme;
        if spec_version == SpecVersion::Spec2021
            && let Some(tone) = self.paired_tone_2021(role)
        {
            return tone;
        }

        let mut tone = definition.tone;
        if let Some((other, delta)) = definition.delta {
            tone = delta.apply(tone, self.tone(other));
        }
        let Some((background, curve)) = definition.contrast else { return tone };
        let background_tone = self.tone(background);
        let ratio = curve.at(contrast_level);
        if !(ratio_of_tones(background_tone, tone) >= ratio && contrast_level >= 0.0) {
            tone = foreground_tone(background_tone, ratio);
        }
        if definition.is_background {
            if spec_version >= SpecVersion::Spec2025 && platform == Platform::Phone {
                if !matches!(role.accent(), Some((_, Part::FixedDim))) {
                    tone = if tone >= 57.0 {
                        clamp(tone, 65.0, 100.0)
                    } else {
                        clamp(tone, 0.0, 49.0)
                    };
                }
            } else if definition.delta.is_none() && (50.0..60.0).contains(&tone) {
                tone = if ratio_of_tones(49.0, background_tone) >= ratio { 49.0 } else { 60.0 };
            }
        }
        match definition.second_background {
            Some(second) => tone_on_both(tone, background_tone, self.tone(second), ratio),
            None => tone,
        }
    }
}

fn tone_on_both(tone: f64, background: f64, second_background: f64, ratio: f64) -> f64 {
    let upper = background.max(second_background);
    let lower = background.min(second_background);
    if ratio_of_tones(upper, tone) >= ratio && ratio_of_tones(lower, tone) >= ratio {
        return tone;
    }
    let light = lighter(upper, ratio);
    if prefers_light_foreground(background) || prefers_light_foreground(second_background) {
        return light.unwrap_or(100.0);
    }
    darker(lower, ratio).or(light).unwrap_or(0.0)
}
