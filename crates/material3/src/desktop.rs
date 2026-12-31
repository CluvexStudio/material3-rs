use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use material3_components::ColorScheme;
use material3_components::dynamic_color::{DynamicScheme, Hct, Platform, SpecVersion, Variant};
use material3_ui::{Color, Preferences, State};

use crate::app::System;

#[cfg(all(feature = "desktop-settings", unix, not(target_vendor = "apple")))]
mod portal;
#[cfg(not(all(feature = "desktop-settings", unix, not(target_vendor = "apple"))))]
mod portal {
    pub fn watch(_: impl Fn(super::Settings) -> bool + Send + 'static) {}
}

const PATIENCE: Duration = Duration::from_millis(100);

const LEAST_CHROMA: f64 = 5.0;

thread_local! {
    static ACCENT: State<Option<Color>> = State::new(None);
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    dark: bool,
    motion: f32,
    font_scale: f32,
    accent: Option<Color>,
}

pub(crate) struct Desktop {
    system: System,
    settings: Receiver<Settings>,
}

impl Desktop {
    pub fn new(system: System, wake: impl Fn() + Send + 'static) -> Self {
        let (sender, settings) = mpsc::channel();
        portal::watch(move |settings| {
            let is_wanted = sender.send(settings).is_ok();
            wake();
            is_wanted
        });
        Self { system, settings }
    }

    pub fn wait(&self) {
        if let Ok(settings) = self.settings.recv_timeout(PATIENCE) {
            self.apply(settings);
        }
    }

    pub fn follow(&self) {
        self.settings.try_iter().for_each(|settings| self.apply(settings));
    }

    fn apply(&self, settings: Settings) {
        self.system.dark.set(settings.dark);
        self.system.font_scale.set(settings.font_scale);
        ACCENT.with(|accent| accent.set(settings.accent));
        Preferences { motion: settings.motion, ..Preferences::current() }.apply();
    }
}

pub(crate) fn colors(dark: bool) -> Option<ColorScheme> {
    let accent = Hct::from_argb(ACCENT.with(|accent| accent.get())?.to_argb());
    let is_gray = accent.chroma() < LEAST_CHROMA;
    let style = if is_gray { Variant::Neutral } else { Variant::TonalSpot };
    let (platform, spec) = (Platform::Phone, SpecVersion::Spec2025);
    let scheme = DynamicScheme::new(accent, style, dark, 0.0, platform, spec);
    Some(ColorScheme::dynamic(&scheme))
}
