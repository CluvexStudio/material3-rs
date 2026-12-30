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
        pub fn modifier(mut self, modifier: material3_ui::Modifier) -> Self {
            self.modifier = self.modifier.then(modifier);
            self
        }
    };
    (enabled) => {
        pub fn enabled(mut self, enabled: bool) -> Self {
            self.enabled = enabled;
            self
        }
    };
    (interaction) => {
        pub fn interaction(mut self, interaction: material3_ui::Interaction) -> Self {
            self.interaction = Some(interaction);
            self
        }
    };
    (on_click) => {
        pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
            self.on_click = Some(std::rc::Rc::new(f));
            self
        }
    };
    (on_change) => {
        pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
            self.on_change = Some(std::rc::Rc::new(f));
            self
        }
    };
    (label) => {
        pub fn label(mut self, label: impl Into<std::rc::Rc<str>>) -> Self {
            self.label = Some(label.into());
            self
        }
    };
    (on_long_click) => {
        pub fn on_long_click(mut self, f: impl Fn() + 'static) -> Self {
            self.on_long_click = Some(std::rc::Rc::new(f));
            self
        }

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
