use std::f32::consts::PI;
use std::rc::Rc;

use material3_icons::{self as icons};
use material3_locale::Label;
use material3_tokens::{
    split_button_large, split_button_medium, split_button_small, split_button_x_large,
    split_button_x_small, state_layer,
};
use material3_ui::{
    Constraints, Corners, Insets, Interaction, Layer, MeasureCx, Modifier, Point, Radii, Semantics,
    Size, Ui, Val,
};

use crate::button::{
    Button, ButtonColors, ButtonShapes, ButtonSize, ButtonStyle, Toggling, toggling_click,
};
use crate::icon::{Icon, IconSource, ToIcon};
use crate::menu::Menu;
use crate::ripple::morph;
use crate::setters::{Slot, setters, slots};
use crate::theme::Material;

struct Metrics {
    gap: f32,
    inner: f32,
    inner_pressed: f32,
    leading: [f32; 2],
    trailing: [f32; 2],
    trailing_icon: f32,
}

impl Metrics {
    fn new(size: ButtonSize) -> Self {
        macro_rules! metrics {
            ($t:ident) => {
                Self {
                    gap: $t::BETWEEN_SPACE,
                    inner: $t::INNER_CORNER_CORNER_SIZE,
                    inner_pressed: $t::INNER_PRESSED_CORNER_CORNER_SIZE,
                    leading: [$t::LEADING_BUTTON_LEADING_SPACE, $t::LEADING_BUTTON_TRAILING_SPACE],
                    trailing: [
                        $t::TRAILING_BUTTON_LEADING_SPACE,
                        $t::TRAILING_BUTTON_TRAILING_SPACE,
                    ],
                    trailing_icon: $t::TRAILING_ICON_SIZE,
                }
            };
        }
        match size {
            ButtonSize::ExtraSmall => metrics!(split_button_x_small),
            ButtonSize::Small => metrics!(split_button_small),
            ButtonSize::Medium => metrics!(split_button_medium),
            ButtonSize::Large => metrics!(split_button_large),
            ButtonSize::ExtraLarge => metrics!(split_button_x_large),
        }
    }

    fn trailing_width(&self) -> f32 {
        (self.trailing[0] + self.trailing_icon + self.trailing[1]).max(MIN_WIDTH)
    }
}

/// A button for an action, with a second button next to it for related actions.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// SplitButton::filled("Send")
///     .icon(icons::SEND)
///     .on_click(|| println!("sent"))
///     .menu(|ui| {
///         MenuItem::new("Send later").icon(icons::SCHEDULE).show(ui);
///         MenuItem::new("Save as draft").icon(icons::DRAFT).show(ui);
///     })
///     .show(ui);
/// # }
/// ```
#[doc(alias = "SplitButtonLayout")]
#[must_use = "call `show` to add the button"]
pub struct SplitButton<'a> {
    label: Rc<str>,
    style: ButtonStyle,
    size: ButtonSize,
    icon: Option<IconSource>,
    shows_label: bool,
    modifier: Modifier,
    enabled: bool,
    interaction: Option<Interaction>,
    on_click: Option<Rc<dyn Fn()>>,
    colors: Option<ButtonColors>,
    trailing_icon: Option<IconSource>,
    trailing_label: Option<Rc<str>>,
    trailing_enabled: Option<bool>,
    on_trailing_click: Option<Rc<dyn Fn()>>,
    toggle: Option<Toggling>,
    menu: Option<Slot<'a>>,
}

impl<'a> SplitButton<'a> {
    /// Creates a button with the given style and label.
    pub fn new(style: ButtonStyle, label: impl Into<Rc<str>>) -> Self {
        Self {
            label: label.into(),
            style,
            size: ButtonSize::Small,
            icon: None,
            shows_label: true,
            modifier: Modifier::new(),
            enabled: true,
            interaction: None,
            on_click: None,
            colors: None,
            trailing_icon: icons::KEYBOARD_ARROW_DOWN.to_icon(),
            trailing_label: None,
            trailing_enabled: None,
            on_trailing_click: None,
            toggle: None,
            menu: None,
        }
    }

    /// Creates a button with solid containers. See [`ButtonStyle::Filled`].
    pub fn filled(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Filled, label)
    }

    /// Creates a button with containers in a softer color. See [`ButtonStyle::Tonal`].
    #[doc(alias = "TonalLeadingButton")]
    pub fn tonal(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Tonal, label)
    }

    /// Creates a button with a shadow. See [`ButtonStyle::Elevated`].
    #[doc(alias = "ElevatedLeadingButton")]
    pub fn elevated(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Elevated, label)
    }

    /// Creates a button with a border. See [`ButtonStyle::Outlined`].
    #[doc(alias = "OutlinedLeadingButton")]
    pub fn outlined(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Outlined, label)
    }

    setters!(modifier enabled interaction on_click);

    /// Sets the size. The default is [`ButtonSize::Small`].
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the icon in front of the label.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Shows only the icon. The label is then the name for screen readers.
    ///
    /// It has no effect without an [`icon`](Self::icon).
    pub fn icon_only(mut self) -> Self {
        self.shows_label = false;
        self
    }

    /// Sets the colors. By default they follow from the theme and the style.
    pub fn colors(mut self, colors: ButtonColors) -> Self {
        self.colors = Some(colors);
        self
    }

    slots! {
        /// Sets the items of a [`Menu`] that the second button opens and closes.
        menu
    }

    /// Makes the second button switch between open and closed, for a menu of your own.
    ///
    /// `open` is the current state. `on_change` receives the new state when the button is clicked.
    /// [`menu`](Self::menu) takes precedence.
    pub fn toggle(mut self, open: bool, on_change: impl Fn(bool) + 'static) -> Self {
        self.toggle = Some((open, Rc::new(on_change)));
        self
    }

    /// Calls `f` when the second button is clicked.
    pub fn on_trailing_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_trailing_click = Some(Rc::new(f));
        self
    }

    /// Sets the icon of the second button, which turns upside down while it is open. The default is
    /// an arrow.
    pub fn trailing_icon(mut self, icon: impl ToIcon) -> Self {
        self.trailing_icon = icon.to_icon();
        self
    }

    /// Sets the name of the second button that screen readers announce.
    pub fn trailing_label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.trailing_label = Some(label.into());
        self
    }

    /// Sets whether the second button reacts to input. By default it follows
    /// [`enabled`](Self::enabled).
    pub fn trailing_enabled(mut self, enabled: bool) -> Self {
        self.trailing_enabled = Some(enabled);
        self
    }

    /// Adds the button to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let m = Metrics::new(self.size);
        let menu_open = ui.remember(|| false);
        if self.menu.is_some() {
            self.toggle = Some((menu_open.get(), Rc::new(move |open| menu_open.set(open))));
        }
        let colors = self.colors.unwrap_or_else(|| self.style.colors(&theme.colors, false));
        let outer = theme.corners(split_button_small::CONTAINER_SHAPE);

        let shape = |inner| Corners::sides(outer, Corners::all(inner));
        let shapes =
            ButtonShapes { rest: shape(m.inner), pressed: shape(m.inner_pressed), checked: outer };
        let vertical = self.size.metrics().vertical;
        let mut leading = Button::new(self.style, self.label)
            .size(self.size)
            .enabled(self.enabled)
            .colors(colors.clone())
            .shapes(shapes)
            .padding(Insets::new(m.leading[0], vertical, m.leading[1], vertical));
        (leading.icon, leading.interaction) = (self.icon.clone(), self.interaction);
        (leading.on_click, leading.is_part) = (self.on_click, true);

        let trailing = Trailing {
            style: self.style,
            size: self.size,
            icon: self.trailing_icon,
            label: self.trailing_label,
            enabled: self.trailing_enabled.unwrap_or(self.enabled),
            colors,
            on_click: self.on_trailing_click,
            toggle: self.toggle,
        };

        let (gap, width) = (m.gap, m.trailing_width());
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| measure(cx, c, gap, width);
        ui.layout(self.modifier.touch_target(), measure, |ui| {
            ui.with_touch_space(f32::INFINITY, |ui| {
                match self.icon.filter(|_| !self.shows_label) {
                    Some(icon) => leading.show_with(ui, |ui| ui.icon(icon)),
                    None => leading.show(ui),
                }
                trailing.show(ui, &m, outer);
            });
            if let Some(menu) = self.menu {
                Menu::new(menu_open.get()).on_dismiss(move || menu_open.set(false)).show(ui, menu);
            }
        });
    }
}

struct Trailing {
    style: ButtonStyle,
    size: ButtonSize,
    icon: Option<IconSource>,
    label: Option<Rc<str>>,
    enabled: bool,
    colors: ButtonColors,
    on_click: Option<Rc<dyn Fn()>>,
    toggle: Option<Toggling>,
}

impl Trailing {
    fn show(self, ui: &mut Ui<'_>, m: &Metrics, outer: Corners) {
        let motion = ui.theme().motion;
        let is_open = self.toggle.as_ref().is_some_and(|toggle| toggle.0);
        let interaction = ui.interaction();
        let shape = |inner| Corners::sides(Corners::all(inner), outer);
        let shapes =
            ButtonShapes { rest: shape(m.inner), pressed: shape(m.inner_pressed), checked: outer };
        let pick = move || shapes.pick(interaction.is_pressed(), is_open);
        let corners = morph(ui, motion.default_effects, pick);

        let mut colors = self.colors;
        if is_open {
            let (container, layer) = (colors.container.clone(), colors.content.clone());
            colors.container = Val::new(move || {
                layer.get().fade(state_layer::PRESSED_OPACITY).over(container.get())
            });
        }
        let mut semantics = Semantics::default();
        if self.toggle.is_some() {
            semantics = semantics.expanded(is_open);
        }
        let size = ui.remember(|| Size::ZERO);
        let label = self.label.unwrap_or_else(|| ui.label(Label::DropdownMenuToggle).into());
        let mut button = Button::new(self.style, label)
            .modifier(Modifier::new().semantics(semantics).size_into(size))
            .size(self.size)
            .enabled(self.enabled)
            .interaction(interaction)
            .colors(colors)
            .padding(Insets::new(m.trailing[0], 0.0, m.trailing[1], 0.0));
        button.shape = Some(corners.into());
        button.on_click = toggling_click(self.toggle, self.on_click);
        button.is_part = true;

        let turn = ui.animate(if is_open { PI } else { 0.0 }, motion.fast_spatial);
        let (rtl, scale) = (ui.is_rtl(), ui.scale());
        let layer = Val::new(move || {
            let Radii([tl, tr, br, bl]) = corners.get().resolve(size.get(), rtl);
            let shift = OPTICAL_SHIFT * ((tl + bl) - (tr + br)) / 2.0;
            let translation = Point::new((shift * scale).round() / scale, 0.0);
            Layer { rotation: turn.get(), translation, ..Layer::default() }
        });
        let icon = Icon::new(self.icon).size(m.trailing_icon);
        button.show_with(ui, |ui| icon.modifier(Modifier::new().layer(layer)).show(ui));
    }
}

const OPTICAL_SHIFT: f32 = 0.11;

const MIN_WIDTH: f32 = 48.0;

fn measure(cx: &mut MeasureCx<'_>, c: Constraints, gap: f32, trailing: f32) -> Size {
    let (gap, trailing) = (cx.round(gap), cx.round(trailing));
    let mut own = c.shrink(gap + trailing, 0.0);
    own.min_width = own.min_width.max(MIN_WIDTH).min(own.max_width);
    let leading = cx.measure(0, own);
    cx.measure(1, Constraints::fixed(Size::new(trailing, leading.height)));
    let size = c.constrain(Size::new(leading.width + gap + trailing, leading.height));
    cx.place_start(0, 0.0, 0.0, size.width);
    cx.place_start(1, leading.width + gap, 0.0, size.width);
    size
}
