use crate::state::State;

/// Settings of the system that components follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preferences {
    /// The factor for the duration of animations. The default is `1.0`, and `0.0` turns them off.
    pub motion: f32,
    /// Whether password fields show the last character for a moment. The default is `true`.
    pub reveals_typing: bool,
    /// The shortest time in seconds for which messages stay visible. The default is `0.0`.
    pub reading_time: f64,
    /// The shortest time in seconds for which messages with an action stay visible. The default is
    /// `0.0`.
    pub reaction_time: f64,
    /// Whether there is a mouse or something similar. The default is `false` on Android and iOS and
    /// `true` elsewhere.
    pub precise_pointer: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            motion: 1.0,
            reveals_typing: true,
            reading_time: 0.0,
            reaction_time: 0.0,
            precise_pointer: cfg!(not(any(target_os = "android", target_os = "ios"))),
        }
    }
}

thread_local! {
    static CURRENT: State<Preferences> = State::new(Preferences::default());
}

impl Preferences {
    /// Returns the settings of this thread and subscribes the reader to changes.
    pub fn current() -> Self {
        CURRENT.with(|current| current.get())
    }

    /// Makes these the settings of this thread.
    pub fn apply(self) {
        CURRENT.with(|current| current.set(self));
    }

    /// Returns whether animations are turned on.
    pub fn is_animated(&self) -> bool {
        self.motion > 0.0
    }
}
