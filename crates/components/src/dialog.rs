use std::rc::Rc;

use material3_tokens::dialog;
use material3_ui::{
    Align, Color, Column, Constraints, Insets, Layer, MeasureCx, Modifier, PointerKind, Popup,
    Role, Semantics, Shape, Size, Stack, TextAlign, Ui, Val,
};

use crate::button::Button;
use crate::color::ColorScheme;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::scrim::Scrim;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::{Content, Material};

const MIN_WIDTH: f32 = 280.0;
const MAX_WIDTH: f32 = 560.0;
const COMPACT_MAX_WIDTH: f32 = 320.0;
const COMPACT: f32 = 600.0;
const MARGIN: f32 = 16.0;

const PADDING: f32 = 24.0;
const ICON_SPACE: f32 = 16.0;
const TITLE_SPACE: f32 = 16.0;
const TEXT_SPACE: f32 = 24.0;
const BUTTON_SPACE: f32 = 8.0;

const INITIAL_SCALE: f32 = 0.8;

/// The colors of a [`Dialog`].
#[derive(Clone, Debug, PartialEq)]
pub struct DialogColors {
    /// The color of the container.
    pub container: Val<Color>,
    /// The color of the icon.
    pub icon: Val<Color>,
    /// The color of the title.
    pub title: Val<Color>,
    /// The color of the text and of your own content.
    pub text: Val<Color>,
}

impl DialogColors {
    /// Returns the default colors in the color scheme `colors`.
    pub fn new(colors: &ColorScheme) -> Self {
        Self {
            container: colors.get(dialog::CONTAINER_COLOR).into(),
            icon: colors.get(dialog::ICON_COLOR).into(),
            title: colors.get(dialog::HEADLINE_COLOR).into(),
            text: colors.get(dialog::SUPPORTING_TEXT_COLOR).into(),
        }
    }
}

/// A window in front of the screen that asks for a decision or gives important information.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| false);
/// let close = move || is_open.set(false);
/// Button::text("Delete").on_click(move || is_open.set(true)).show(ui);
/// Dialog::new(is_open.get())
///     .title("Delete this album?")
///     .text("Its photos stay in your library.")
///     .confirm("Delete", close)
///     .cancel("Cancel", close)
///     .on_dismiss(close)
///     .show(ui);
/// # }
/// ```
#[doc(alias = "AlertDialog")]
#[doc(alias = "BasicAlertDialog")]
#[must_use = "call `show` to add the dialog"]
pub struct Dialog<'a> {
    open: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    modifier: Modifier,
    max_width: Option<f32>,
    colors: Option<DialogColors>,
    shape: Option<Val<Shape>>,
    icon: Option<IconSource>,
    title: Option<Rc<str>>,
    text: Option<Rc<str>>,
    content: Option<Slot<'a>>,
    confirm: Option<Button>,
    cancel: Option<Button>,
}

impl<'a> Dialog<'a> {
    /// Creates a dialog that is visible while `open` is `true`.
    pub fn new(open: bool) -> Self {
        Self {
            open,
            on_dismiss: None,
            modifier: Modifier::new(),
            max_width: None,
            colors: None,
            shape: None,
            icon: None,
            title: None,
            text: None,
            content: None,
            confirm: None,
            cancel: None,
        }
    }

    /// Calls `f` when the user wants to close the dialog with a click outside of it, the escape key
    /// or the back gesture.
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    setters!(modifier);

    /// Sets the largest width in dp.
    ///
    /// The default is 320 dp in windows narrower than 600 dp and 560 dp in others.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: DialogColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the icon above the title. With an icon, the title is centered.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets the title, which is also the name for screen readers.
    pub fn title(mut self, title: impl Into<Rc<str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the text below the title. It scrolls if it is too long for the window.
    pub fn text(mut self, text: impl Into<Rc<str>>) -> Self {
        self.text = Some(text.into());
        self
    }

    slots! {
        /// Sets the content below the text, for example a list of options.
        content
    }

    /// Sets the button that confirms, with its label. `f` runs on a click and has to close the
    /// dialog.
    pub fn confirm(self, label: impl Into<Rc<str>>, f: impl Fn() + 'static) -> Self {
        self.confirm_button(Button::text(label).on_click(f))
    }

    /// Sets the button that confirms. It replaces [`confirm`](Self::confirm).
    pub fn confirm_button(mut self, button: Button) -> Self {
        self.confirm = Some(button);
        self
    }

    /// Sets the button that cancels, with its label. `f` runs on a click and has to close the
    /// dialog.
    pub fn cancel(self, label: impl Into<Rc<str>>, f: impl Fn() + 'static) -> Self {
        self.cancel_button(Button::text(label).on_click(f))
    }

    /// Sets the button that cancels. It replaces [`cancel`](Self::cancel).
    pub fn cancel_button(mut self, button: Button) -> Self {
        self.cancel = Some(button);
        self
    }

    /// Adds the dialog to the interface.
    #[track_caller]
    pub fn show(mut self, ui: &mut Ui<'_>) {
        let colors = self.colors.clone().unwrap_or_else(|| DialogColors::new(&ui.colors()));
        let (icon, title, text) = (self.icon.take(), self.title.clone(), self.text.take());
        let (content, cancel, confirm) =
            (self.content.take(), self.cancel.take(), self.confirm.take());
        let has_buttons = cancel.is_some() || confirm.is_some();
        let (align, text_align) = match icon {
            Some(_) => (Align::TOP_CENTER, TextAlign::Center),
            None => (Align::TOP_START, TextAlign::Start),
        };
        let above = |space| Modifier::new().padding(Insets::new(0.0, 0.0, 0.0, space));
        let mut headline = ui.theme().style(dialog::HEADLINE_FONT);
        let (mut padding, mut text_space) = (PADDING, TEXT_SPACE);
        if ui.theme().precise_pointer {
            (padding, text_space) = (20.0, 16.0);
            (headline.size, headline.line_height) = (20.0, Some(26.0));
        }
        self.show_with(ui, |ui| {
            Column::new().modifier(Modifier::new().padding_all(padding)).show(ui, |ui| {
                if let Some(icon) = icon {
                    let modifier = above(ICON_SPACE).align(align);
                    Icon::new(icon).tint(colors.icon).modifier(modifier).show(ui);
                }
                if let Some(title) = title {
                    Text::new(title)
                        .style(headline)
                        .color(colors.title)
                        .align(text_align)
                        .modifier(above(TITLE_SPACE).align(align))
                        .show(ui);
                }
                let space = if has_buttons { text_space } else { 0.0 };
                if let Some(text) = text {
                    let space = if content.is_some() { TITLE_SPACE } else { space };
                    let scroll = ui.scroll_state();
                    let modifier = above(space).weight_loose(1.0).vertical_scroll(scroll);
                    ui.stack(modifier, |ui| ui.text(text));
                }
                if let Some(content) = content {
                    ui.stack(above(space).weight_loose(1.0), content);
                }
                if has_buttons {
                    actions(ui, Modifier::new().align(Align::TOP_END), cancel, confirm);
                }
            });
        });
    }

    /// Adds the dialog with your own content instead of the icon, the texts and the buttons.
    ///
    /// The title is then only the name for screen readers.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let motion = ui.theme().motion;
        ui.presence(self.open, motion.default_effects, motion.fast_effects, |ui, alpha| {
            let size = ui.anim(alpha.peek());
            ui.effect((), move || size.animate_to(1.0, motion.default_spatial));
            let layer = Val::new(move || {
                let scale = INITIAL_SCALE + (1.0 - INITIAL_SCALE) * size.get();
                Layer { alpha: alpha.get(), ..Layer::scale(scale) }
            });

            let mut popup = Popup::window().inert(!self.open);
            if let Some(f) = self.on_dismiss.clone() {
                popup = popup.on_dismiss(move || f());
            }
            popup.show(ui, Modifier::new(), |ui| {
                let mut scrim = Scrim::new(alpha);
                if let Some(f) = self.on_dismiss {
                    scrim = scrim.modifier(Modifier::new().on_pointer(move |event| {
                        if event.kind == PointerKind::Up {
                            f();
                        }
                        true
                    }));
                }
                scrim.show(ui);
                let theme = ui.theme();
                let colors = self.colors.unwrap_or_else(|| DialogColors::new(&theme.colors));
                let mut semantics = Semantics::role(Role::Dialog);
                semantics.label = self.title;

                let (window, safe) = (ui.window_size(), ui.safe_area());
                let limit = if window.width < COMPACT { COMPACT_MAX_WIDTH } else { MAX_WIDTH };
                let width = window.width - safe.start - safe.end - 2.0 * MARGIN;
                let width = self.max_width.unwrap_or(limit).min(width);
                let height = window.height - safe.top - safe.bottom - 2.0 * MARGIN;
                let modifier = Modifier::new()
                    .align(Align::CENTER)
                    .padding(safe)
                    .then(self.modifier)
                    .width_in(MIN_WIDTH.min(width), width)
                    .height_in(0.0, height)
                    .layer(layer);
                let shape =
                    self.shape.unwrap_or_else(|| theme.corners(dialog::CONTAINER_SHAPE).into());
                let (modifier, _) = Surface::new()
                    .modifier(modifier)
                    .color(colors.container)
                    .shape(shape)
                    .semantics(semantics)
                    .decorate(ui);
                Stack::new().modifier(modifier).stretch().show(ui, |ui| {
                    let ambient = Content {
                        color: colors.text,
                        style: theme.style(dialog::SUPPORTING_TEXT_FONT),
                        icon_size: dialog::ICON_SIZE,
                    };
                    ui.with_safe_area(Insets::ZERO, |ui| ui.provide(ambient, content));
                });
            });
        });
    }
}

pub(crate) fn actions(
    ui: &mut Ui<'_>,
    modifier: Modifier,
    cancel: Option<Button>,
    confirm: Option<Button>,
) {
    let measure = |cx: &mut MeasureCx<'_>, c: Constraints| {
        let mut line = Size::ZERO;
        let mut widest = 0.0f32;
        for i in 0..cx.len() {
            let size = cx.measure(i, c.loose());
            let space = if i > 0 { BUTTON_SPACE } else { 0.0 };
            line = Size::new(line.width + space + size.width, line.height.max(size.height));
            widest = widest.max(size.width);
        }
        if line.width <= c.max_width {
            let size = c.constrain(line);
            let mut x = size.width - line.width;
            for i in 0..cx.len() {
                cx.place_start(i, x, 0.0, size.width);
                x += cx.size(i).width + BUTTON_SPACE;
            }
            return size;
        }
        let width = c.constrain_width(widest);
        let mut y = 0.0;
        for i in (0..cx.len()).rev() {
            let size = cx.size(i);
            cx.place_start(i, width - size.width, y, width);
            y += size.height;
        }
        Size::new(width, c.constrain_height(y))
    };
    ui.layout(modifier, measure, |ui| {
        if let Some(button) = cancel {
            button.show(ui);
        }
        if let Some(button) = confirm {
            button.show(ui);
        }
    });
}
