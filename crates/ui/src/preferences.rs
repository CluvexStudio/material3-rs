use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preferences {
    pub motion: f32,
    pub reveals_typing: bool,
    pub reading_time: f64,
    pub reaction_time: f64,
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
    pub fn current() -> Self {
        CURRENT.with(|current| current.get())
    }

    pub fn apply(self) {
        CURRENT.with(|current| current.set(self));
    }

    pub fn is_animated(&self) -> bool {
        self.motion > 0.0
    }
}
