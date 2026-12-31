use super::contrast_curve::ContrastCurve;
use super::resolver::{Definition, Resolver, ToneDelta};
use super::role::{Accent, Part};
use super::roles_2025::{RATIO_1_5, RATIO_3, RATIO_4_5, RATIO_6, RATIO_7, RATIO_9, RATIO_11};
use super::{Platform, Role};
use crate::math::clamp;

impl Resolver<'_> {
    pub(super) fn define_2026(&self, role: Role) -> Definition {
        if let Some((accent, part)) = role.accent() {
            return self.define_accent_2026(accent, part);
        }
        let palettes = &self.scheme.palettes;
        let surface = |dark, light, chroma_multiplier| Definition {
            chroma_multiplier,
            ..Definition::background(palettes.neutral, self.by_mode(dark, light))
        };
        let foreground = |curve: ContrastCurve| {
            let background = self.highest_surface();
            Definition {
                chroma_multiplier: 1.7,
                ..Definition::new(palettes.neutral, self.tone(background)).on(background, curve)
            }
        };
        match role {
            Role::Background | Role::Surface => surface(4.0, 98.0, 1.0),
            Role::SurfaceDim => surface(4.0, 87.0, self.by_mode(1.0, 1.7)),
            Role::SurfaceBright => surface(18.0, 98.0, self.by_mode(1.7, 1.0)),
            Role::SurfaceContainerLowest => surface(0.0, 100.0, 1.0),
            Role::SurfaceContainerLow => surface(6.0, 96.0, 1.25),
            Role::SurfaceContainer => surface(9.0, 94.0, 1.4),
            Role::SurfaceContainerHigh => surface(12.0, 92.0, 1.5),
            Role::SurfaceContainerHighest | Role::SurfaceVariant => surface(15.0, 90.0, 1.7),
            Role::OnSurface => foreground(self.by_mode(RATIO_11, RATIO_9)),
            Role::OnBackground => {
                let tone = match self.scheme.platform {
                    Platform::Phone => self.tone(Role::OnSurface),
                    Platform::Watch => 100.0,
                };
                Definition { tone, ..self.define_2026(Role::OnSurface) }
            }
            Role::OnSurfaceVariant => foreground(self.by_mode(RATIO_6, RATIO_4_5)),
            Role::Outline => foreground(RATIO_3),
            Role::OutlineVariant => foreground(RATIO_1_5),
            Role::InverseSurface => surface(98.0, 4.0, 1.7),
            Role::SurfaceTint => self.define_accent_2026(Accent::Primary, Part::Base),
            _ => self.define_2025(role),
        }
    }

    fn define_accent_2026(&self, accent: Accent, part: Part) -> Definition {
        let palette = self.palette(accent);
        let highest_surface = self.highest_surface();
        let container = |tone| {
            let definition = Definition::background(palette, tone);
            if self.scheme.contrast_level > 0.0 {
                definition.on(highest_surface, RATIO_1_5)
            } else {
                definition
            }
        };
        let foreground = |on: Part, curve: ContrastCurve| {
            let background = accent.role(on);
            Definition::new(palette, self.tone(background)).on(background, curve)
        };
        let on_fixed = |curve: ContrastCurve| {
            let is_light = self.tone(accent.role(Part::Fixed)) > 57.0;
            foreground(if is_light { Part::FixedDim } else { Part::Fixed }, curve)
        };
        match part {
            Part::Base | Part::Dim => {
                let delta = ToneDelta::AtLeast(self.by_mode(5.0, -5.0));
                Definition {
                    delta: (self.scheme.platform == Platform::Phone)
                        .then(|| (accent.role(Part::Container), delta)),
                    ..Definition::background(palette, self.base_tone_2026(accent))
                        .on(highest_surface, RATIO_4_5)
                }
            }
            Part::On => foreground(Part::Base, RATIO_6),
            Part::Container => container(self.container_tone_2026(accent, self.scheme.is_dark)),
            Part::OnContainer => foreground(Part::Container, RATIO_6),
            Part::Fixed => container(self.container_tone_2026(accent, false)),
            Part::FixedDim => {
                let fixed = accent.role(Part::Fixed);
                Definition {
                    delta: Some((fixed, ToneDelta::Exactly(-5.0))),
                    ..container(self.tone(fixed))
                }
            }
            Part::OnFixed => on_fixed(RATIO_7),
            Part::OnFixedVariant => on_fixed(RATIO_4_5),
        }
    }

    fn base_tone_2026(&self, accent: Accent) -> f64 {
        match accent {
            Accent::Primary if self.is_source_grayish() => self.by_mode(80.0, 40.0),
            Accent::Primary => self.scheme.source.tone(),
            Accent::Secondary if self.scheme.is_dark => self.lowest_tone(accent, 0.0, 100.0),
            Accent::Secondary | Accent::Error => self.highest_tone(accent, 0.0, 100.0),
            Accent::Tertiary => self.scheme.second_source.tone(),
        }
    }

    fn container_tone_2026(&self, accent: Accent, is_dark: bool) -> f64 {
        let near = |tone: f64, lowest: f64| {
            if tone > 55.0 { clamp(tone, 61.0, 90.0) } else { clamp(tone, lowest, 49.0) }
        };
        match (accent, is_dark) {
            (Accent::Primary, false) if self.is_source_grayish() => 90.0,
            (Accent::Primary, _) => near(self.scheme.source.tone(), 30.0),
            (Accent::Secondary, true) => self.lowest_tone(accent, 20.0, 49.0),
            (Accent::Secondary, false) => self.highest_tone(accent, 61.0, 90.0),
            (Accent::Tertiary, _) => near(self.scheme.second_source.tone(), 20.0),
            (Accent::Error, true) => self.lowest_tone(accent, 0.0, 100.0),
            (Accent::Error, false) => self.highest_tone(accent, 0.0, 100.0),
        }
    }

    fn is_source_grayish(&self) -> bool {
        self.scheme.source.chroma() <= 12.0
    }
}
