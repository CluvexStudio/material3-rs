use std::rc::Rc;

use material3_icons::{self as icons};
use material3_tokens::{fab_menu_baseline as tokens, fab_primary_container};
use material3_ui::{
    Align, Axis, Color, Column, Constraints, Corners, Cross, Insets, Interaction, Intrinsic, Key,
    KeyEvent, MeasureCx, Modifier, Role, Semantics, Size, Stack, Ui, Val,
};

use crate::color::ColorScheme;
use crate::fab::{FabSize, pop};
use crate::icon::{IconSource, ToIcon, draw_icon};
use crate::setters::setters;
use crate::surface::Surface;
use crate::theme::{Content, Material};
use crate::tooltip::{Tooltip, TooltipPosition};

const BUTTON: u32 = 0;
const ITEMS: u32 = 1;

/// The colors of a [`FabMenu`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FabMenuColors {
    /// The color of the button while the menu is closed.
    pub button: Color,
    /// The color of the icon in the button while the menu is closed.
    pub icon: Color,
    /// The color of the button while the menu is open.
    pub close_button: Color,
    /// The color of the icon in the button while the menu is open.
    pub close_icon: Color,
    /// The color of the container of the items.
    pub item: Color,
    /// The color of the text and the icons of the items.
    pub item_content: Color,
}

impl FabMenuColors {
    fn new(button: Color, icon: Color, close_button: Color, close_icon: Color) -> Self {
        Self { button, icon, close_button, close_icon, item: button, item_content: icon }
    }

    /// Returns colors based on the primary color. They are the default.
    pub fn primary(c: &ColorScheme) -> Self {
        Self::new(c.primary_container, c.on_primary_container, c.primary, c.on_primary)
    }

    /// Returns colors based on the secondary color.
    pub fn secondary(c: &ColorScheme) -> Self {
        Self::new(c.secondary_container, c.on_secondary_container, c.secondary, c.on_secondary)
    }

    /// Returns colors based on the tertiary color.
    pub fn tertiary(c: &ColorScheme) -> Self {
        Self::new(c.tertiary_container, c.on_tertiary_container, c.tertiary, c.on_tertiary)
    }
}

/// A floating action button that opens a menu with related actions above it.
///
/// While the menu is open, the button turns into a close button.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| false);
/// FabMenu::new(is_open.get(), icons::ADD, "New")
///     .item(icons::DESCRIPTION, "Document", || println!("new document"))
///     .item(icons::MAIL, "Message", || println!("new message"))
///     .on_change(move |open| is_open.set(open))
///     .show(ui);
/// # }
/// ```
#[doc(alias = "FloatingActionButtonMenu")]
#[doc(alias = "ToggleFloatingActionButton")]
#[derive(Clone)]
#[must_use = "call `show` to add the menu"]
pub struct FabMenu {
    open: bool,
    icon: Option<IconSource>,
    label: Rc<str>,
    items: Vec<Item>,
    size: FabSize,
    visible: bool,
    origin: Align,
    colors: Option<FabMenuColors>,
    on_change: Option<Rc<dyn Fn(bool)>>,
    interaction: Option<Interaction>,
    modifier: Modifier,
}

#[derive(Clone)]
struct Item {
    icon: Option<IconSource>,
    label: Rc<str>,
    on_click: Rc<dyn Fn()>,
}

impl FabMenu {
    /// Creates a menu that is open or closed, with the icon and the name of its button.
    ///
    /// The name appears in a tooltip and is what screen readers announce.
    pub fn new(open: bool, icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self {
            open,
            icon: icon.to_icon(),
            label: label.into(),
            items: Vec::new(),
            size: FabSize::default(),
            visible: true,
            origin: Align::BOTTOM_END,
            colors: None,
            on_change: None,
            interaction: None,
            modifier: Modifier::new(),
        }
    }

    setters!(modifier interaction);

    /// Calls `f` with `true` when the menu should open and with `false` when it should close.
    ///
    /// It should close after a click on the button or an item, and when the user goes back.
    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Adds an item. `on_click` runs after the menu has been asked to close.
    #[doc(alias = "FloatingActionButtonMenuItem")]
    pub fn item(
        mut self,
        icon: impl ToIcon,
        label: impl Into<Rc<str>>,
        on_click: impl Fn() + 'static,
    ) -> Self {
        let (icon, label) = (icon.to_icon(), label.into());
        self.items.push(Item { icon, label, on_click: Rc::new(on_click) });
        self
    }

    /// Sets the size of the button. [`FabSize::Small`] has the same effect as [`FabSize::Regular`],
    /// the default.
    pub fn size(mut self, size: FabSize) -> Self {
        self.size = if size == FabSize::Small { FabSize::Regular } else { size };
        self
    }

    /// Shows or hides the button with an animation. The button of an open menu is always visible.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Sets the point from which the button grows when it appears. The default is
    /// [`Align::BOTTOM_END`].
    ///
    /// Its horizontal part also sets the side at which the items are aligned.
    pub fn origin(mut self, origin: Align) -> Self {
        self.origin = origin;
        self
    }

    /// Sets the colors. The default is [`FabMenuColors::primary`].
    pub fn colors(mut self, colors: FabMenuColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the button and its menu to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.scope(move |ui| self.build(ui));
    }

    fn build(&self, ui: &mut Ui<'_>) {
        let open = self.open;
        let button = self.interaction.unwrap_or_else(|| ui.interaction());
        let first = ui.interaction();
        let in_items = ui.remember(|| false);
        let on_change = self.on_change.clone();
        let change: Rc<dyn Fn(bool)> = Rc::new(move |open| {
            if in_items.peek() {
                button.request_focus();
            }
            on_change.iter().for_each(|f| f(open));
        });
        let close = change.clone();
        ui.on_back(open, move || close(false));
        let keys = move |event: &KeyEvent| {
            let to = match event.key {
                Key::Down if open && button.is_focused() => first,
                Key::Up if first.is_focused() => button,
                _ => return false,
            };
            if event.pressed {
                to.request_focus();
            }
            true
        };

        let (side, bias) = (self.size.metrics().size, self.origin.x);
        let is_tall = ui.remember(|| false);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let [button, items] = [BUTTON, ITEMS].map(|id| cx.find(id));
            let [button_size, items_size] =
                [button, items].map(|part| part.map_or(Size::ZERO, |i| cx.measure(i, c.loose())));
            if let Some(i) = items
                && !cx.is_intrinsic()
            {
                let height = cx.intrinsic(i, Axis::Vertical, Intrinsic::Max, c.max().width);
                is_tall.set(height > c.max().height);
            }
            let space = if button.is_some() { side } else { 0.0 };
            let (width, height) = (space.max(items_size.width), space.max(items_size.height));
            let start = |part: Size| (width - part.width) * (1.0 + bias) / 2.0;
            if let Some(i) = items {
                cx.place_start(i, start(items_size), 0.0, width);
            }
            if let Some(i) = button {
                cx.place_start(i, start(button_size), height - side, width);
            }
            Size::new(width, height)
        };
        ui.layout(self.modifier.clone().on_key(keys), measure, |ui| {
            pop(ui, self.visible || open, self.origin, |ui, modifier| {
                let modifier = Modifier::new().layout_id(BUTTON).z_index(1.0).then(modifier);
                let position = match open {
                    false => TooltipPosition::Above,
                    true if bias < 0.0 => TooltipPosition::End,
                    true => TooltipPosition::Start,
                };
                let tooltip = Tooltip::new(self.label.clone()).modifier(modifier);
                let change = change.clone();
                let surface = Surface::new().interaction(button).on_click(move || change(!open));
                tooltip.position(position).show(ui, |ui| self.show_button(ui, surface));
            });

            let motion = ui.theme().motion.slow_effects;
            ui.presence(open, motion, motion, |ui, progress| {
                let scroll = ui.scroll_state();
                let modifier = Modifier::new()
                    .layout_id(ITEMS)
                    .inert(!open)
                    .focus_within(in_items)
                    .semantics(Semantics::role(Role::Menu).label(self.label.clone()))
                    .when(is_tall.get(), |modifier| modifier.vertical_scroll(scroll))
                    .padding(Insets::new(0.0, 0.0, 0.0, side + tokens::CLOSE_BUTTON_BETWEEN_SPACE));
                let count = self.items.len();
                let shown = move || {
                    let shown = progress.get() * count as f32;
                    if open && count as f32 - shown < 1.0 { count } else { shown as usize }
                };
                let column = Column::new().modifier(modifier).align(Cross::Bias(bias));
                column.spaced(tokens::ITEM_BETWEEN_SPACE).show(ui, |ui| {
                    for (i, item) in self.items.iter().enumerate() {
                        let (change, on_click) = (change.clone(), item.on_click.clone());
                        let mut surface = Surface::new().on_click(move || {
                            change(false);
                            on_click();
                        });
                        if i == 0 {
                            surface = surface.interaction(first);
                        }
                        let shown = move || i + shown() >= count;
                        ui.with_touch_space(f32::INFINITY, |ui| {
                            ui.key(i, |ui| {
                                self.show_item(ui, item, surface, progress.peek(), shown);
                            });
                        });
                    }
                });
            });
        });
    }

    fn colors_in(&self, ui: &Ui<'_>) -> FabMenuColors {
        self.colors.unwrap_or_else(|| FabMenuColors::primary(&ui.colors()))
    }

    fn show_button(&self, ui: &mut Ui<'_>, surface: Surface) {
        let (theme, colors, m) = (ui.theme(), self.colors_in(ui), self.size.metrics());
        let progress = ui.animate(self.open as u8 as f32, theme.motion.fast_spatial);
        let mix = move |from: f32, to: f32| Val::new(move || from + (to - from) * progress.get());
        let blend = move |from: Color, to: Color| Val::new(move || from.lerp(to, progress.get()));
        let square = |side: Val<f32>| Modifier::new().size_of(side.map(Size::square));

        let open_corners = Corners::all(tokens::CLOSE_BUTTON_CONTAINER_HEIGHT / 2.0);
        let corners = theme.corners(m.shape);
        let (modifier, color) = surface
            .color(blend(colors.button, colors.close_button))
            .content_color(blend(colors.icon, colors.close_icon))
            .shape(Val::new(move || corners.lerp(open_corners, progress.get())))
            .elevation(fab_primary_container::CONTAINER_ELEVATION)
            .semantics(Semantics::role(Role::Button).label(self.label.clone()).expanded(self.open))
            .decorate(ui);
        let modifier = modifier.then(square(mix(m.size, tokens::CLOSE_BUTTON_CONTAINER_HEIGHT)));
        let icon = self.icon.clone();
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
            ui.canvas(square(mix(m.icon_size, tokens::CLOSE_BUTTON_ICON_SIZE)), move |c| {
                let icon = if progress.get() > 0.5 { icons::CLOSE.to_icon() } else { icon.clone() };
                draw_icon(c, icon, color.get());
            });
        });
    }

    fn show_item(
        &self,
        ui: &mut Ui<'_>,
        item: &Item,
        surface: Surface,
        initial: f32,
        is_shown: impl Fn() -> bool + 'static,
    ) {
        let (theme, colors, bias) = (ui.theme(), self.colors_in(ui), self.origin.x);
        let motion = theme.motion;
        let (size, opacity) = (ui.anim(initial), ui.anim(initial));
        ui.watch(move || {
            let target = is_shown() as u8 as f32;
            if size.target() != target {
                size.animate_to(target, motion.fast_spatial);
                opacity.animate_to(target, motion.fast_effects);
            }
        });
        let (modifier, color) = surface
            .modifier(Modifier::new().alpha(opacity))
            .color(colors.item)
            .content_color(colors.item_content)
            .shape(theme.corners(tokens::ITEM_CONTAINER_SHAPE))
            .semantics(Semantics::role(Role::MenuItem))
            .decorate(ui);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let (gap, sides) = (
                tokens::ITEM_ICON_LABEL_SPACE,
                tokens::ITEM_LEADING_SPACE + tokens::ITEM_TRAILING_SPACE,
            );
            let mut content = Size::new(-gap, tokens::ITEM_CONTAINER_HEIGHT);
            for i in 0..cx.len() {
                let size = cx.measure(i, c.loose().shrink(sides + content.width + gap, 0.0));
                content.width += gap + size.width;
                content.height = content.height.max(size.height);
            }
            let full = (content.width + sides).max(tokens::ITEM_CONTAINER_HEIGHT);
            let width = full * size.get().max(0.0);
            let mut x = (width - full) * (1.0 + bias) / 2.0 + (full - content.width) / 2.0;
            for i in 0..cx.len() {
                let size = cx.size(i);
                cx.place_start(i, x, (content.height - size.height) / 2.0, width);
                x += size.width + gap;
            }
            Size::new(width, content.height)
        };
        ui.layout(modifier, measure, |ui| {
            let style = theme.style(tokens::ITEM_LABEL_TEXT);
            let ambient = Content { color, style, icon_size: tokens::ITEM_ICON_SIZE };
            ui.provide(ambient, |ui| {
                ui.icon(item.icon.clone());
                if !item.label.is_empty() {
                    ui.text(item.label.clone());
                }
            });
        });
    }
}
