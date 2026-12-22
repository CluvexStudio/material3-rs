use std::collections::HashMap;
use std::mem;
use std::thread;

use material3_ui::Color;
use zbus::MatchRule;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;
use zbus::zvariant::{OwnedValue, Value};

use super::Settings;

const NAME: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const INTERFACE: &str = "org.freedesktop.portal.Settings";

const COMMON: &str = "org.freedesktop.appearance";
const GNOME: &str = "org.gnome.desktop.interface";
const KDE: &str = "org.kde.kdeglobals.KDE";

type Groups = HashMap<String, HashMap<String, OwnedValue>>;

pub fn watch(report: impl Fn(Settings) -> bool + Send + 'static) {
    let thread = thread::Builder::new().name("desktop settings".to_owned());
    _ = thread.spawn(move || follow(report));
}

fn follow(report: impl Fn(Settings) -> bool) -> zbus::Result<()> {
    let bus = Connection::session()?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(NAME)?.path(PATH)?;
    let rule = rule.interface(INTERFACE)?.member("SettingChanged")?.build();
    let changes = MessageIterator::for_match_rule(rule, &bus, None)?;
    let groups = vec![COMMON, GNOME, KDE];
    let reply = bus.call_method(Some(NAME), PATH, Some(INTERFACE), "ReadAll", &(groups,))?;
    let mut groups: Groups = reply.body().deserialize()?;
    let mut known = Settings::of(&groups);
    if !report(known) {
        return Ok(());
    }
    for change in changes {
        let body = change?.body();
        let Ok((group, key, value)) = body.deserialize::<(String, String, OwnedValue)>() else {
            continue;
        };
        groups.entry(group).or_default().insert(key, value);
        let settings = Settings::of(&groups);
        if mem::replace(&mut known, settings) != settings && !report(settings) {
            break;
        }
    }
    Ok(())
}

impl Settings {
    fn of(groups: &Groups) -> Self {
        let find = |group: &str, key: &str| groups.get(group)?.get(key).map(|value| &**value);
        let number = |group, key| find(group, key).and_then(number);
        let motion = match number(COMMON, "reduced-motion") {
            Some(1.0) => 0.0,
            _ if number(GNOME, "enable-animations") == Some(0.0) => 0.0,
            _ => number(KDE, "AnimationDurationFactor").unwrap_or(1.0).max(0.0),
        };
        let font_scale = number(GNOME, "text-scaling-factor").unwrap_or(1.0);
        Self {
            dark: number(COMMON, "color-scheme") == Some(1.0),
            motion: motion as f32,
            font_scale: font_scale.max(0.5).min(3.0) as f32,
            accent: find(COMMON, "accent-color").and_then(color),
        }
    }
}

fn number(value: &Value<'_>) -> Option<f64> {
    match value {
        Value::Value(value) => number(value),
        Value::Bool(value) => Some(f64::from(u8::from(*value))),
        Value::I32(value) => Some(f64::from(*value)),
        Value::U32(value) => Some(f64::from(*value)),
        Value::F64(value) => Some(*value),
        Value::Str(value) => value.parse().ok(),
        _ => None,
    }
}

fn color(value: &Value<'_>) -> Option<Color> {
    let fields = match value {
        Value::Value(value) => return color(value),
        Value::Structure(value) => value.fields(),
        _ => return None,
    };
    let [r, g, b] = fields else { return None };
    let part = |value| number(value).filter(|part| (0.0..=1.0).contains(part));
    Some(Color::new(part(r)? as f32, part(g)? as f32, part(b)? as f32, 1.0))
}
