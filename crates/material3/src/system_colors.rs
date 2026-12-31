use material3_components::ColorScheme;

/// Returns the color scheme that the system suggests.
///
/// On Android it follows from the wallpaper, on Linux from the accent color of the desktop. Returns
/// `None` if the system has none.
#[doc(alias = "dynamicLightColorScheme")]
#[doc(alias = "dynamicDarkColorScheme")]
pub fn system_colors(dark: bool) -> Option<ColorScheme> {
    #[cfg(target_os = "android")]
    {
        use std::sync::OnceLock;

        static SCHEMES: OnceLock<[Option<ColorScheme>; 2]> = OnceLock::new();
        let schemes = SCHEMES
            .get_or_init(|| [false, true].map(|dark| lookup::scheme(dark, crate::android::colors)));
        schemes[usize::from(dark)]
    }
    #[cfg(not(target_os = "android"))]
    crate::desktop::colors(dark)
}

#[cfg(target_os = "android")]
mod lookup {
    use material3_components::dynamic_color::Hct;
    use material3_components::{ColorKey, ColorScheme};
    use material3_ui::Color;

    pub fn scheme(dark: bool, find: impl Fn(&[String]) -> Vec<u32>) -> Option<ColorScheme> {
        let base = if dark { ColorScheme::dark() } else { ColorScheme::light() };
        let mut keys = Vec::new();
        ColorScheme::from_fn(|key| {
            keys.push(key);
            Color::TRANSPARENT
        });

        let names: Vec<_> = keys.iter().map(|key| role(*key, dark).unwrap_or_default()).collect();
        let found = find(&names);
        if found.first().is_some_and(|primary| *primary != 0) {
            let mut colors = keys.iter().zip(found);
            return Some(ColorScheme::from_fn(|_| match colors.next() {
                Some((key, 0)) => base.get(*key),
                Some((_, argb)) => Color::argb(argb),
                None => unreachable!("every key has a value"),
            }));
        }

        let names: Vec<_> = keys
            .iter()
            .map(|key| {
                let (palette, tone) = tone(*key, dark)?;
                let shade = match tone {
                    95 => 50,
                    tone if tone % 10 == 0 => (100 - tone) * 10,
                    _ => return None,
                };
                Some(format!("system_{palette}_{shade}"))
            })
            .map(Option::unwrap_or_default)
            .chain(["system_neutral2_600".into()])
            .collect();
        let found = find(&names);
        let neutral = Hct::from_argb(*found.last().filter(|argb| **argb != 0)?);
        let mut colors = keys.iter().zip(found);
        Some(ColorScheme::from_fn(|_| match colors.next() {
            Some((key, 0)) => match tone(*key, dark) {
                Some((_, tone)) => {
                    let color = Hct::new(neutral.hue(), neutral.chroma(), f64::from(tone));
                    Color::argb(color.to_argb())
                }
                None => base.get(*key),
            },
            Some((_, argb)) => Color::argb(argb),
            None => unreachable!("every key has a value"),
        }))
    }

    fn role(key: ColorKey, dark: bool) -> Option<String> {
        use ColorKey as K;
        let (same, opposite) = if dark { ("_dark", "_light") } else { ("_light", "_dark") };
        Some(match key {
            K::Error | K::OnError | K::ErrorContainer | K::OnErrorContainer | K::Scrim => {
                return None;
            }
            K::InversePrimary => format!("system_primary{opposite}"),
            K::InverseSurface => format!("system_surface{opposite}"),
            K::InverseOnSurface => format!("system_on_surface{opposite}"),
            K::SurfaceTint => format!("system_primary{same}"),
            _ => {
                let mut name = String::from("system");
                for c in format!("{key:?}").chars() {
                    if c.is_uppercase() {
                        name.push('_');
                    }
                    name.push(c.to_ascii_lowercase());
                }
                if name.contains("fixed") { name } else { name + same }
            }
        })
    }

    fn tone(key: ColorKey, dark: bool) -> Option<(&'static str, u32)> {
        use ColorKey as K;
        let (palette, light, night) = match key {
            K::Error | K::OnError | K::ErrorContainer | K::OnErrorContainer => return None,
            K::Primary | K::SurfaceTint => ("accent1", 40, 80),
            K::OnPrimary => ("accent1", 100, 20),
            K::PrimaryContainer => ("accent1", 90, 30),
            K::OnPrimaryContainer => ("accent1", 10, 90),
            K::InversePrimary => ("accent1", 80, 40),
            K::PrimaryFixed => ("accent1", 90, 90),
            K::PrimaryFixedDim => ("accent1", 80, 80),
            K::OnPrimaryFixed => ("accent1", 10, 10),
            K::OnPrimaryFixedVariant => ("accent1", 30, 30),
            K::Secondary => ("accent2", 40, 80),
            K::OnSecondary => ("accent2", 100, 20),
            K::SecondaryContainer => ("accent2", 90, 30),
            K::OnSecondaryContainer => ("accent2", 10, 90),
            K::SecondaryFixed => ("accent2", 90, 90),
            K::SecondaryFixedDim => ("accent2", 80, 80),
            K::OnSecondaryFixed => ("accent2", 10, 10),
            K::OnSecondaryFixedVariant => ("accent2", 30, 30),
            K::Tertiary => ("accent3", 40, 80),
            K::OnTertiary => ("accent3", 100, 20),
            K::TertiaryContainer => ("accent3", 90, 30),
            K::OnTertiaryContainer => ("accent3", 10, 90),
            K::TertiaryFixed => ("accent3", 90, 90),
            K::TertiaryFixedDim => ("accent3", 80, 80),
            K::OnTertiaryFixed => ("accent3", 10, 10),
            K::OnTertiaryFixedVariant => ("accent3", 30, 30),
            K::Background | K::Surface => ("neutral2", 98, 6),
            K::OnBackground | K::OnSurface => ("neutral2", 10, 90),
            K::SurfaceVariant => ("neutral2", 90, 30),
            K::OnSurfaceVariant => ("neutral2", 30, 80),
            K::InverseSurface => ("neutral2", 20, 90),
            K::InverseOnSurface => ("neutral2", 95, 20),
            K::Outline => ("neutral2", 50, 60),
            K::OutlineVariant => ("neutral2", 80, 30),
            K::Scrim => ("neutral2", 0, 0),
            K::SurfaceBright => ("neutral2", 98, 24),
            K::SurfaceDim => ("neutral2", 87, 6),
            K::SurfaceContainer => ("neutral2", 94, 12),
            K::SurfaceContainerHigh => ("neutral2", 92, 17),
            K::SurfaceContainerHighest => ("neutral2", 90, 22),
            K::SurfaceContainerLow => ("neutral2", 96, 10),
            K::SurfaceContainerLowest => ("neutral2", 100, 4),
        };
        Some((palette, if dark { night } else { light }))
    }
}
