use std::f32::consts::PI;
use std::ops::Range;
use std::rc::Rc;

use material3_icons::{ARROW_DROP_DOWN, CHECK};
use material3_tokens::TypeKey;
use material3_ui::{
    Click, Insets, Key, KeyEvent, Layer, Modifier, Role, Semantics, SpanStyle, State, TextState,
    Ui, Val,
};

use crate::Label;
use crate::icon::{Icon, ToIcon};
use crate::menu::{Menu, MenuItem};
use crate::text::Text;
use crate::text_field::{Opener, TextField};
use crate::theme::Material;

const ITEM_PADDING: Insets = Insets::horizontal(16.0);

/// A text field with a menu of options.
///
/// [`Dropdown::new`] lets the user choose one of the options. In [`Dropdown::editable`] the user
/// can also type, and the menu offers the options that fit.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let size = ui.remember(|| None);
/// Dropdown::new(&["Small", "Medium", "Large"], size.get())
///     .label("Size")
///     .on_select(move |index| size.set(Some(index)))
///     .show(ui);
/// # }
/// ```
///
/// A field that can be edited:
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let city = ui.text_state("");
/// Dropdown::editable(&["Berlin", "Lisbon", "Oslo"], city).label("City").show(ui);
/// # }
/// ```
#[doc(alias = "ExposedDropdownMenuBox")]
#[doc(alias = "Select")]
#[doc(alias = "ComboBox")]
#[doc(alias = "Autocomplete")]
#[must_use = "call `show` to add the dropdown"]
#[doc(alias = "ExposedDropdownMenu")]
pub struct Dropdown<'a> {
    field: TextField<'a>,
    choices: Choices,
}

struct Choices {
    options: Vec<Rc<str>>,
    selected: Option<usize>,
    text: Option<TextState>,
    filter: Box<dyn Fn(&str, &str) -> bool>,
    on_select: Option<Box<dyn Fn(usize)>>,
    item: Option<Box<dyn Fn(usize, MenuItem<'static>) -> MenuItem<'static>>>,
    height: f32,
}

impl Choices {
    fn new(options: &[impl AsRef<str>]) -> Self {
        Self {
            options: options.iter().map(|option| option.as_ref().into()).collect(),
            selected: None,
            text: None,
            filter: Box::new(|typed, option| find(option, typed).is_some()),
            on_select: None,
            item: None,
            height: f32::INFINITY,
        }
    }
}

impl<'a> Dropdown<'a> {
    /// Creates a dropdown that shows the option at index `selected`. With `None` the field is
    /// empty.
    pub fn new(options: &[impl AsRef<str>], selected: impl Into<Option<usize>>) -> Self {
        let choices = Choices { selected: selected.into(), ..Choices::new(options) };
        let text = choices.selected.and_then(|i| choices.options.get(i)).cloned();
        Self { field: TextField::choice(text.unwrap_or_default()), choices }
    }

    /// Creates a dropdown in which the user can type. `text` holds the text of the field.
    ///
    /// A chosen option replaces the text.
    pub fn editable(options: &[impl AsRef<str>], text: TextState) -> Self {
        let choices = Choices { text: Some(text), ..Choices::new(options) };
        Self { field: TextField::filled(text).single_line(), choices }
    }

    /// Calls `f` with the index of an option when it is chosen in the menu.
    pub fn on_select(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.choices.on_select = Some(Box::new(f));
        self
    }

    /// Sets which options an editable dropdown offers while the user types.
    ///
    /// `f` receives the typed text and an option. By default an option fits if it contains the
    /// text, regardless of upper and lower case.
    pub fn filter(mut self, f: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.choices.filter = Box::new(f);
        self
    }

    /// Changes the menu item of every option. `f` receives the index of the option and its item.
    ///
    /// The dropdown sets what a click does afterwards, so [`MenuItem::on_click`] has no effect
    /// here.
    pub fn item(
        mut self,
        f: impl Fn(usize, MenuItem<'static>) -> MenuItem<'static> + 'static,
    ) -> Self {
        self.choices.item = Some(Box::new(f));
        self
    }

    /// Sets the largest height of the menu in dp. By default there is no limit but the window.
    pub fn menu_height(mut self, max: f32) -> Self {
        self.choices.height = max;
        self
    }

    /// Changes the text field, for options that the dropdown does not have itself.
    pub fn field(mut self, f: impl FnOnce(TextField<'a>) -> TextField<'a>) -> Self {
        self.field = f(self.field);
        self
    }

    /// Gives the field an outline instead of a filled container.
    pub fn outlined(mut self) -> Self {
        self.field.outlined = true;
        self
    }

    /// Sets the label, which is also the name for screen readers.
    pub fn label(self, label: impl Into<Rc<str>>) -> Self {
        self.field(|field| field.label(label))
    }

    /// Sets the text that an empty field shows.
    ///
    /// If there is a label inside the field or in its outline, the placeholder appears only with
    /// focus.
    pub fn placeholder(self, placeholder: impl Into<Rc<str>>) -> Self {
        self.field(|field| field.placeholder(placeholder))
    }

    /// Sets the icon in front of the text.
    pub fn leading_icon(self, icon: impl ToIcon) -> Self {
        self.field(|field| field.leading_icon(icon))
    }

    /// Sets the text below the container, for example a hint or an error message.
    pub fn supporting(self, text: impl Into<Rc<str>>) -> Self {
        self.field(|field| field.supporting(text))
    }

    /// Marks the content as wrong, with the error colors and for screen readers. The default is
    /// `false`.
    pub fn error(self, error: bool) -> Self {
        self.field(|field| field.error(error))
    }

    /// Sets whether the component reacts to input. The default is `true`.
    pub fn enabled(self, enabled: bool) -> Self {
        self.field(|field| field.enabled(enabled))
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(self, modifier: Modifier) -> Self {
        self.field(|field| field.modifier(modifier))
    }

    /// Adds the dropdown to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let Self { mut field, choices } = self;
        let (text, choices) = (choices.text, Rc::new(choices));
        let interaction = *field.interaction.get_or_insert_with(|| ui.interaction());
        let menu = MenuState {
            open: ui.remember(|| false),
            shown: ui.remember(|| false),
            typed: ui.remember(|| false),
            entered: ui.remember(|| false),
            offer: ui.remember(Offer::default),
        };
        let (enabled, searched) = (field.enabled, choices.clone());
        ui.watch(move || menu.search(&searched, enabled));
        let toggle: Rc<dyn Fn()> = Rc::new(move || {
            if menu.shown.peek() {
                menu.close();
            } else {
                interaction.request_focus();
                menu.open.set(true);
            }
        });

        let label = Semantics::role(Role::Button).label(ui.label(Label::DropdownMenuToggle));
        let button = text.map(|_| (label, toggle.clone()));
        field.trailing.get_or_insert_with(|| Box::new(move |ui| arrow(ui, menu.shown, button)));
        if text.is_some() {
            let toggle = toggle.clone();
            let keys = Modifier::new().on_key(move |event| menu.key(event, &*toggle));
            let revise = field.revise.take();
            field = field.modifier(keys).revise(move |edit| {
                revise.iter().for_each(|revise| revise(edit));
                menu.typed.set(true);
                menu.open.set(true);
            });
            let leave = move |is_focused: bool| {
                if !is_focused && !menu.entered.peek() {
                    menu.close();
                }
            };
            ui.on_change(move || interaction.is_focused(), leave);
        }

        let name = field.name();
        let show_menu = move |ui: &mut Ui<'_>, overhang| {
            ui.scope(move |ui| choices.show(ui, menu, name.clone(), overhang));
        };
        field.opener = Some(Opener { open: menu.shown, toggle, menu: Box::new(show_menu) });
        field.build(ui);
    }
}

#[derive(Clone, Default, PartialEq)]
struct Offer {
    options: Vec<usize>,
    typed: String,
}

#[derive(Clone, Copy)]
struct MenuState {
    open: State<bool>,
    shown: State<bool>,
    typed: State<bool>,
    entered: State<bool>,
    offer: State<Offer>,
}

impl MenuState {
    fn close(self) {
        self.open.set(false);
        self.entered.set(false);
    }

    fn search(self, choices: &Choices, enabled: bool) {
        let mut offer = Offer::default();
        if self.open.get() && enabled {
            if let Some(text) = choices.text.filter(|_| self.typed.get()) {
                offer.typed = text.text().trim().to_owned();
            }
            let fits = |i: &usize| {
                offer.typed.is_empty() || (choices.filter)(&offer.typed, &choices.options[*i])
            };
            offer.options = (0..choices.options.len()).filter(fits).collect();
        }
        self.shown.set(!offer.options.is_empty());
        if !offer.options.is_empty() {
            self.offer.set(offer);
        }
    }

    fn key(self, event: &KeyEvent, toggle: &dyn Fn()) -> bool {
        if !event.pressed || event.modifiers.shift {
            return false;
        }
        match event.key {
            Key::Enter => toggle(),
            Key::Tab | Key::Down | Key::Up if self.shown.peek() => self.entered.set(true),
            _ => return false,
        }
        true
    }
}

impl Choices {
    fn show(
        self: &Rc<Self>,
        ui: &mut Ui<'_>,
        state: MenuState,
        name: Option<Rc<str>>,
        overhang: f32,
    ) {
        let scroll = ui.scroll_state();
        let typed = move || state.offer.with(|offer| offer.typed.clone());
        ui.on_change(
            move || (state.shown.get(), typed()),
            move |(is_shown, _)| {
                if is_shown {
                    scroll.scroll_to(0.0);
                }
            },
        );
        let modal = self.text.is_none() || state.entered.get();
        let mut menu = Menu::of_field(state.shown.get(), overhang, modal)
            .on_dismiss(move || state.close())
            .modifier(Modifier::new().height_in(0.0, self.height))
            .scroll(scroll);
        if let Some(name) = name {
            menu = menu.label(name);
        }
        menu.show(ui, |ui| {
            let Offer { options, typed } = state.offer.get();
            for i in options {
                ui.key(i, |ui| self.option(ui, state, i, &typed));
            }
        });
    }

    fn option(self: &Rc<Self>, ui: &mut Ui<'_>, state: MenuState, i: usize, typed: &str) {
        let option = &self.options[i];
        let mut label = Text::new(option.clone()).style(TypeKey::BodyLarge);
        if let Some(found) = find(option, typed).filter(|found| !found.is_empty()) {
            label = label.span(found, SpanStyle { underline: true, ..SpanStyle::default() });
        }
        let is_selected = match self.text {
            Some(text) => text.with(|text| *text == **option),
            None => self.selected == Some(i),
        };
        let mut item =
            MenuItem::new(label).selected(is_selected).selected_icon(CHECK).padding(ITEM_PADDING);
        if let Some(change) = &self.item {
            item = change(i, item);
        }
        let this = self.clone();
        let choose = move || {
            if let Some(text) = this.text {
                text.set_text(&*this.options[i]);
                state.typed.set(false);
            }
            this.on_select.iter().for_each(|f| f(i));
        };
        item.on_click(choose).closes(true).show(ui);
    }
}

fn arrow(ui: &mut Ui<'_>, open: State<bool>, button: Option<(Semantics, Rc<dyn Fn()>)>) {
    let mut modifier = Modifier::new();
    if let Some((semantics, toggle)) = button {
        let semantics = Val::new(move || semantics.clone().expanded(open.get()));
        let click = Click::shared(ui.interaction(), toggle).focusable(false);
        modifier = modifier.touch_target().semantics(semantics).click(click);
    }
    let turned =
        Val::new(move || Layer { rotation: if open.get() { PI } else { 0.0 }, ..Layer::default() });
    Icon::new(ARROW_DROP_DOWN).modifier(modifier.layer(turned)).show(ui);
}

fn find(text: &str, typed: &str) -> Option<Range<usize>> {
    let fold = |c: char| {
        let c = match c {
            'ي' => 'ی',
            'ك' => 'ک',
            c => c,
        };
        c.to_lowercase()
    };
    text.char_indices().find_map(|(start, _)| {
        let mut typed = typed.chars().flat_map(fold).peekable();
        for (i, c) in text[start..].char_indices() {
            if typed.peek().is_none() {
                return Some(start..start + i);
            }
            for c in fold(c) {
                if typed.next_if_eq(&c).is_none() && typed.peek().is_some() {
                    return None;
                }
            }
        }
        typed.peek().is_none().then_some(start..text.len())
    })
}
