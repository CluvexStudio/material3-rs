use material3_ui::Ui;

pub(crate) type Slot<'a> = Box<dyn FnOnce(&mut Ui<'_>) + 'a>;

macro_rules! slots {
    ($($(#[$doc:meta])* $name:ident)*) => {
        $(
            $(#[$doc])*
            pub fn $name(mut self, content: impl FnOnce(&mut material3_ui::Ui<'_>) + 'a) -> Self {
                self.$name = Some(Box::new(content));
                self
            }
        )*
    };
}

macro_rules! setters {
    ($($name:ident)*) => { $(crate::setters::setter!($name);)* };
}

macro_rules! setter {
    (modifier) => {
        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: material3_ui::Modifier) -> Self {
            self.modifier = self.modifier.then(modifier);
            self
        }
    };
    (enabled) => {
        /// Sets whether the component reacts to input. The default is `true`.
        pub fn enabled(mut self, enabled: bool) -> Self {
            self.enabled = enabled;
            self
        }
    };
    (interaction) => {
        /// Reports presses, hovering, dragging and focus to `interaction`, so that others can
        /// follow them.
        pub fn interaction(mut self, interaction: material3_ui::Interaction) -> Self {
            self.interaction = Some(interaction);
            self
        }
    };
    (on_click) => {
        /// Calls `f` when the component is clicked, also with the keyboard or by a screen reader.
        pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
            self.on_click = Some(std::rc::Rc::new(f));
            self
        }
    };
    (on_change) => {
        /// Calls `f` with the new value when the component is switched.
        pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
            self.on_change = Some(std::rc::Rc::new(f));
            self
        }
    };
    (label) => {
        /// Sets the name that screen readers announce.
        pub fn label(mut self, label: impl Into<std::rc::Rc<str>>) -> Self {
            self.label = Some(label.into());
            self
        }
    };
    (on_long_click) => {
        /// Calls `f` after a long press or a click with the secondary mouse button.
        pub fn on_long_click(mut self, f: impl Fn() + 'static) -> Self {
            self.on_long_click = Some(std::rc::Rc::new(f));
            self
        }

        /// Sets what screen readers announce as the effect of a long press.
        #[doc(alias = "onLongClickLabel")]
        pub fn long_click_label(mut self, label: impl Into<std::rc::Rc<str>>) -> Self {
            self.long_click_label = Some(label.into());
            self
        }
    };
}

pub(crate) use setter;
pub(crate) use setters;
#[allow(unused_imports)]
pub(crate) use slots;
