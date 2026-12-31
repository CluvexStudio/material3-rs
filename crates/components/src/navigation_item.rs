use std::rc::Rc;

use material3_tokens::{
    navigation_bar as bar, navigation_bar_horizontal_item as bar_beside,
    navigation_bar_vertical_item as bar_below, navigation_rail_collapsed as collapsed,
    navigation_rail_horizontal_item as rail_beside, navigation_rail_vertical_item as rail_below,
    state_layer,
};
use material3_ui::{
    Anim, Axis, Brush, Click, Color, Constraints, Interaction, Intrinsic, MeasureCx, Modifier,
    Path, Point, Radii, Rect, Role, Semantics, Shape, Size, TextAlign, Ui, Val,
};

use crate::badge::{Badge, corner};
use crate::color::ColorScheme;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::navigation_drawer::NavigationDrawerItem;
use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::{Slot, setters};
use crate::text::Text;
use crate::theme::{Content, Material};

pub(crate) const ICON_SIZE: f32 = bar::ITEM_ICON_SIZE;
pub(crate) const MIN_SIZE: Size = Size::square(48.0);
const ICON_PADDING: [f32; 2] = [
    (bar_below::ACTIVE_INDICATOR_WIDTH - ICON_SIZE) / 2.0,
    (bar_below::ACTIVE_INDICATOR_HEIGHT - ICON_SIZE) / 2.0,
];
const LONELY_ICON_PADDING: f32 = 16.0;
const LABEL_SPACE: f32 = bar::ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE;
const BESIDE_PADDING: [f32; 2] = [
    bar_beside::ACTIVE_INDICATOR_LEADING_SPACE,
    (bar_beside::ACTIVE_INDICATOR_HEIGHT - ICON_SIZE) / 2.0,
];

pub(crate) const RAIL_MARGIN: f32 = 20.0;
const RAIL_BESIDE_PADDING: f32 = (rail_beside::ACTIVE_INDICATOR_HEIGHT - ICON_SIZE) / 2.0;

pub(crate) const FLOATING_MIN_SIZE: Size = Size::new(72.0, 56.0);
const FLOATING_BELOW_PADDING: [f32; 2] = [16.0, 4.0];
const FLOATING_BESIDE_PADDING: [f32; 2] = [20.0, 4.0];
const FLOATING_BESIDE_SPACE: f32 = 4.0;

const ICON: u32 = 0;
const LABEL_BELOW: u32 = 1;
const LABEL_BESIDE: u32 = 2;
const BADGE: u32 = 3;

/// The place of the icon of a [`NavigationItem`] in relation to its label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "NavigationItemIconPosition")]
pub enum IconPosition {
    /// Above the label.
    #[default]
    Top,
    /// In front of the label.
    Start,
}

/// The items of a navigation bar or rail that show their label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "alwaysShowLabel")]
pub enum NavigationLabels {
    /// All items.
    #[default]
    Always,
    /// Only the selected item.
    Selected,
    /// No item. The labels are then only names for screen readers.
    Never,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    pub kind: Kind,
    pub labels: NavigationLabels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Bar(IconPosition),
    TallBar,
    NarrowRail,
    Rail(Anim<f32>),
    FloatingBar(IconPosition),
    Drawer,
}

impl Default for Kind {
    fn default() -> Self {
        Self::Bar(IconPosition::Top)
    }
}

/// The colors of a [`NavigationItem`] in its states.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationItemColors {
    /// The color of the shape behind the selected item.
    pub indicator: Color,
    /// The color of the icon if the item is selected.
    pub selected_icon: Color,
    /// The color of the label if the item is selected and the label is below the indicator.
    pub selected_label: Color,
    /// The color of the label if the item is selected and the label is on the indicator.
    pub selected_label_on_indicator: Color,
    /// The color of the icon.
    pub icon: Color,
    /// The color of the label.
    pub label: Color,
    /// The color of the icon if the item is disabled.
    pub disabled_icon: Color,
    /// The color of the label if the item is disabled.
    pub disabled_label: Color,
}

impl NavigationItemColors {
    /// Returns the default colors in the color scheme `colors`.
    pub fn new(colors: &ColorScheme) -> Self {
        let icon = colors.get(bar::ITEM_INACTIVE_ICON_COLOR);
        let label = colors.get(bar::ITEM_INACTIVE_LABEL_TEXT_COLOR);
        Self {
            indicator: colors.get(bar::ITEM_ACTIVE_INDICATOR_COLOR),
            selected_icon: colors.get(bar::ITEM_ACTIVE_ICON_COLOR),
            selected_label: colors.get(bar::ITEM_ACTIVE_LABEL_TEXT_COLOR),
            selected_label_on_indicator: colors.get(bar::ITEM_ACTIVE_ICON_COLOR),
            icon,
            label,
            disabled_icon: icon.fade(state_layer::DISABLED_OPACITY),
            disabled_label: label.fade(state_layer::DISABLED_OPACITY),
        }
    }

    pub(crate) fn icon(&self, selected: bool, enabled: bool) -> Color {
        match (enabled, selected) {
            (false, _) => self.disabled_icon,
            (true, true) => self.selected_icon,
            (true, false) => self.icon,
        }
    }

    pub(crate) fn label(&self, selected: bool, enabled: bool, on_indicator: bool) -> Color {
        match (enabled, selected) {
            (false, _) => self.disabled_label,
            (true, true) if on_indicator => self.selected_label_on_indicator,
            (true, true) => self.selected_label,
            (true, false) => self.label,
        }
    }
}

/// A destination in a [`NavigationBar`](crate::NavigationBar), a
/// [`NavigationRail`](crate::NavigationRail), a [`NavigationDrawer`](crate::NavigationDrawer), a
/// [`FloatingNavigationBar`](crate::FloatingNavigationBar) or a
/// [`NavigationSuite`](crate::NavigationSuite).
///
/// The item takes the form that suits its surroundings.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let page = ui.remember(|| 0);
/// NavigationBar::new().show(ui, |ui| {
///     NavigationItem::new(icons::HOME, "Home")
///         .selected_icon(icons::HOME.filled())
///         .selected(page.get() == 0)
///         .on_click(move || page.set(0))
///         .show(ui);
///     NavigationItem::new(icons::PERSON, "Profile")
///         .selected_icon(icons::PERSON.filled())
///         .selected(page.get() == 1)
///         .on_click(move || page.set(1))
///         .show(ui);
/// });
/// # }
/// ```
#[doc(alias = "NavigationBarItem")]
#[doc(alias = "ShortNavigationBarItem")]
#[doc(alias = "NavigationRailItem")]
#[doc(alias = "WideNavigationRailItem")]
#[doc(alias = "FloatingNavigationBarItem")]
#[must_use = "call `show` to add the item"]
pub struct NavigationItem {
    pub(crate) icon: Option<IconSource>,
    selected_icon: Option<IconSource>,
    pub(crate) label: Rc<str>,
    pub(crate) badge: Option<Badge>,
    pub(crate) selected: bool,
    pub(crate) colors: Option<NavigationItemColors>,
    pub(crate) modifier: Modifier,
    pub(crate) enabled: bool,
    pub(crate) interaction: Option<Interaction>,
    pub(crate) on_click: Option<Rc<dyn Fn()>>,
}

impl NavigationItem {
    /// Creates an item with an icon and a label.
    pub fn new(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self {
            icon: icon.to_icon(),
            selected_icon: None,
            label: label.into(),
            badge: None,
            selected: false,
            colors: None,
            modifier: Modifier::new(),
            enabled: true,
            interaction: None,
            on_click: None,
        }
    }

    /// Creates an item with a label and without an icon.
    pub fn text(label: impl Into<Rc<str>>) -> Self {
        Self::new(None::<IconSource>, label)
    }

    /// Sets whether the item is the current destination. The default is `false`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets the icon of the selected item, usually the filled form of the icon.
    pub fn selected_icon(mut self, icon: impl ToIcon) -> Self {
        self.selected_icon = icon.to_icon();
        self
    }

    /// Sets a badge on the icon, for example the number of new messages.
    pub fn badge(mut self, badge: impl Into<Badge>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: NavigationItemColors) -> Self {
        self.colors = Some(colors);
        self
    }

    setters!(modifier enabled interaction on_click);

    /// Adds the item to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, None));
    }

    /// Adds the item with your own content instead of the icon.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, icon: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, Some(Box::new(icon))));
    }

    fn build(mut self, ui: &mut Ui<'_>, custom_icon: Option<Slot<'_>>) {
        let Place { kind, labels } = ui.local::<Place>().map(|place| *place).unwrap_or_default();
        let selected = self.selected;
        if let Some(icon) = self.selected_icon.take().filter(|_| selected) {
            self.icon = Some(icon);
        }
        if kind == Kind::Drawer {
            return NavigationDrawerItem::from(self).within_drawer(ui, custom_icon);
        }

        let theme = ui.theme();
        let motion = &theme.motion;
        let colors = self.colors.unwrap_or_else(|| NavigationItemColors::new(&theme.colors));
        let (enabled, interaction) =
            (self.enabled, self.interaction.unwrap_or_else(|| ui.interaction()));
        let (width_motion, fade_motion) = match kind {
            Kind::TallBar | Kind::NarrowRail => (motion.fast_spatial, motion.default_effects),
            _ => (motion.default_spatial, motion.default_spatial),
        };
        let width = ui.animate(selected as u8 as f32, width_motion);
        let fade = ui.animate(selected as u8 as f32, fade_motion);

        let indicator = ui.remember(|| Rect::ZERO);
        let outline = Val::new(move || {
            let rect = indicator.get();
            Shape::path(move |_, _| {
                Path::build(|b| {
                    b.rrect(rect, Radii::FULL.resolve(rect.size()));
                })
            })
        });
        let mut semantics = Semantics::role(Role::Tab).selected(selected).label(self.label.clone());
        semantics.value = self.badge.as_ref().and_then(Badge::words);
        let min = if matches!(kind, Kind::FloatingBar(_)) { FLOATING_MIN_SIZE } else { MIN_SIZE };
        let on_click = self.on_click.unwrap_or_else(|| Rc::new(|| ()));

        let modifier = self.modifier.default_min_size(min.width, min.height);
        let modifier = focus_ring(modifier, ui, &theme, interaction, &outline)
            .semantics(semantics)
            .click(Click::shared(interaction, on_click).enabled(enabled))
            .draw_behind(move |c| {
                let (full, alpha) = (indicator.get(), fade.get().clamp(0.0, 1.0));
                if alpha <= 0.0 {
                    return;
                }
                let width = full.width() * width.get().max(0.0);
                let left = match kind {
                    Kind::Rail(_) if c.is_rtl() => full.x1 - width,
                    Kind::Rail(_) => full.x0,
                    _ => full.center().x - width / 2.0,
                };
                let rect = Rect::new(left, full.y0, left + width, full.y1);
                c.fill_rrect(rect, Radii::FULL, &Brush::Solid(colors.indicator.fade(alpha)));
            });
        let modifier =
            feedback(modifier, &theme, interaction, ui.content_color(), Area::Pill(indicator));

        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let shown = match labels {
                NavigationLabels::Selected => width.get().clamp(0.0, 1.0),
                _ => 1.0,
            };
            let parts = Parts::measure(kind, cx, c, shown);
            let area = parts.indicator;
            let area = if cx.is_rtl() {
                Rect::new(parts.size.width - area.x1, area.y0, parts.size.width - area.x0, area.y1)
            } else {
                area
            };
            if !cx.is_intrinsic() {
                let [x0, y0, x1, y1] = [area.x0, area.y0, area.x1, area.y1].map(|v| cx.round(v));
                indicator.set(Rect::new(x0, y0, x1, y1));
            }
            parts.place(cx);
            parts.size
        };
        ui.layout(modifier, measure, |ui| {
            let color = ui.animate(colors.icon(selected, enabled), motion.default_effects);
            let place = Modifier::new().layout_id(ICON);
            if let Some(icon) = custom_icon {
                let style = theme.style(bar_below::LABEL_TEXT_FONT);
                let content = Content { color: color.into(), style, icon_size: ICON_SIZE };
                ui.stack(place, |ui| ui.provide(content, icon));
            } else if let Some(icon) = self.icon {
                Icon::new(icon).tint(color).size(ICON_SIZE).modifier(place).show(ui);
            }

            let label = |ui: &mut Ui<'_>, id: u32, style, on_indicator, alpha: Val<f32>| {
                let color = colors.label(selected, enabled, on_indicator);
                let align = if id == LABEL_BELOW { TextAlign::Center } else { TextAlign::Start };
                Text::new(self.label.clone())
                    .style(style)
                    .color(ui.animate(color, motion.default_effects))
                    .align(align)
                    .modifier(Modifier::new().layout_id(id).alpha(alpha))
                    .show(ui);
            };
            let fade = match labels {
                NavigationLabels::Selected => Val::from(fade),
                _ => 1.0.into(),
            };
            match kind {
                _ if labels == NavigationLabels::Never => {}
                Kind::Bar(IconPosition::Start) => {
                    label(ui, LABEL_BESIDE, bar_beside::LABEL_TEXT_FONT, true, fade);
                }
                Kind::FloatingBar(position) => {
                    let id = if position == IconPosition::Top { LABEL_BELOW } else { LABEL_BESIDE };
                    label(ui, id, bar_below::LABEL_TEXT_FONT, true, fade);
                }
                Kind::Rail(expansion) => {
                    let below = Val::new(move || fade.get() * crossfade(expansion.get())[0]);
                    label(ui, LABEL_BELOW, rail_below::LABEL_TEXT_FONT, false, below);
                    let beside = Val::new(move || crossfade(expansion.get())[1]);
                    label(ui, LABEL_BESIDE, rail_beside::LABEL_TEXT_FONT, true, beside);
                }
                _ => label(ui, LABEL_BELOW, bar_below::LABEL_TEXT_FONT, false, fade),
            }
            if let Some(badge) = self.badge {
                badge.modifier(Modifier::new().layout_id(BADGE)).show(ui);
            }
        });
    }
}

fn crossfade(expansion: f32) -> [f32; 2] {
    let alpha = (4.0 * (expansion - 0.5).powi(2)).min(1.0);
    if expansion < 0.5 { [alpha, 0.0] } else { [0.0, alpha] }
}

pub(crate) fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

struct Parts {
    size: Size,
    indicator: Rect,
    icon: Point,
    label: Point,
}

impl Parts {
    fn measure(kind: Kind, cx: &mut MeasureCx<'_>, c: Constraints, shown: f32) -> Self {
        let mut fixed = |id: u32| {
            let part = cx.find(id)?;
            let mut size = cx.measure(part, Constraints::UNBOUNDED);
            if cx.is_intrinsic() {
                size.width = cx.intrinsic(part, Axis::Horizontal, Intrinsic::Max, f32::INFINITY);
            }
            Some(size)
        };
        let (icon, badge) = (fixed(ICON), fixed(BADGE));
        let overhang = badge.zip(icon).map_or(0.0, |(badge, icon)| {
            corner(badge, icon.to_rect()).x + badge.width - icon.width
        });
        let has_icon = icon.is_some();
        let icon = icon.unwrap_or(Size::ZERO);
        let may_wrap = shown >= 1.0 || matches!(kind, Kind::Rail(_));
        let mut measure = |id: u32, width: f32| {
            let width = if may_wrap { width.max(0.0) } else { f32::INFINITY };
            let c = Constraints::new(0.0, width, 0.0, f32::INFINITY);
            cx.find(id).map(|part| cx.measure(part, c))
        };
        let mut beside = |taken: f32, space: f32| {
            let free = c.max_width - taken - icon.width;
            let label = measure(LABEL_BESIDE, free - space)?;
            Some((label, space.max(overhang.min(free - label.width))))
        };
        match kind {
            Kind::Bar(IconPosition::Start) | Kind::FloatingBar(IconPosition::Start) => {
                let is_floating = matches!(kind, Kind::FloatingBar(_));
                let (padding, space) = if is_floating {
                    (FLOATING_BESIDE_PADDING, FLOATING_BESIDE_SPACE)
                } else {
                    (BESIDE_PADDING, LABEL_SPACE)
                };
                let space = if has_icon { space } else { 0.0 };
                let (label, space) = beside(2.0 * padding[0], space).unwrap_or_default();
                let content = Size::new(
                    icon.width + (space + label.width) * shown,
                    icon.height.max(label.height),
                );
                let parts = Self::inside(c, content, padding, |area| {
                    let y = |part: Size| area.center().y - part.height / 2.0;
                    let label_left = area.x0 + icon.width + space;
                    [Point::new(area.x0, y(icon)), Point::new(label_left, y(label))]
                });
                if is_floating { parts.filled() } else { parts }
            }
            Kind::FloatingBar(IconPosition::Top) => {
                let padding = FLOATING_BELOW_PADDING;
                let label = measure(LABEL_BELOW, c.max_width - 2.0 * padding[0]);
                let label = label.unwrap_or(Size::ZERO);
                let content = Size::new(icon.width.max(label.width), icon.height + label.height);
                let parts = Self::inside(c, content, padding, |area| {
                    let x = |part: Size| area.center().x - part.width / 2.0;
                    let icon_top = lerp(area.center().y - icon.height / 2.0, area.y0, shown);
                    [Point::new(x(icon), icon_top), Point::new(x(label), area.y1 - label.height)]
                });
                parts.filled()
            }
            Kind::Rail(expansion) => {
                let taken = RAIL_MARGIN + 2.0 * rail_below::LEADING_SPACE;
                let beside = beside(taken, rail_beside::ICON_LABEL_SPACE);
                let below = measure(LABEL_BELOW, c.max_width.min(collapsed::CONTAINER_WIDTH));
                Self::rail(c, icon, below.zip(beside), expansion.get().max(0.0), shown)
            }
            _ => Self::below(kind, c, icon, measure(LABEL_BELOW, c.max_width), shown),
        }
    }

    fn below(kind: Kind, c: Constraints, icon: Size, label: Option<Size>, shown: f32) -> Self {
        let [x, y] = match (kind, label) {
            (Kind::NarrowRail, None) => [LONELY_ICON_PADDING; 2],
            _ => ICON_PADDING,
        };
        let below = label.map_or(0.0, |label| y + LABEL_SPACE + label.height);
        let [top, bottom] = if let Kind::Bar(_) = kind {
            [bar_below::CONTAINER_BETWEEN_SPACE + y, bar_below::CONTAINER_BETWEEN_SPACE]
        } else {
            [((c.min_height - icon.height - below) / 2.0).max(y); 2]
        };
        let indicator = Size::new(icon.width + 2.0 * x, icon.height + 2.0 * y);
        let label_size = label.unwrap_or(Size::ZERO);
        let size = c.constrain(Size::new(
            indicator.width.max(label_size.width),
            top + icon.height + below + bottom,
        ));
        let middle = (size.height - icon.height) / 2.0;
        let icon_top = if label.is_some() { lerp(middle, top, shown) } else { middle };
        let center = size.width / 2.0;
        Self {
            size,
            indicator: Rect::from_center_size(
                Point::new(center, icon_top + icon.height / 2.0),
                indicator,
            ),
            icon: Point::new(center - icon.width / 2.0, icon_top),
            label: Point::new(
                center - label_size.width / 2.0,
                icon_top + icon.height + y + LABEL_SPACE,
            ),
        }
    }

    fn inside(
        c: Constraints,
        content: Size,
        padding: [f32; 2],
        place: impl FnOnce(Rect) -> [Point; 2],
    ) -> Self {
        let indicator =
            Size::new(content.width + 2.0 * padding[0], content.height + 2.0 * padding[1]);
        let size = c.constrain(indicator);
        let [icon, label] = place(Rect::from_center_size(size.center(), content));
        Self { size, indicator: Rect::from_center_size(size.center(), indicator), icon, label }
    }

    fn filled(self) -> Self {
        Self { indicator: self.size.to_rect(), ..self }
    }

    fn rail(
        c: Constraints,
        icon: Size,
        labels: Option<(Size, (Size, f32))>,
        t: f32,
        shown: f32,
    ) -> Self {
        const START: f32 = rail_below::LEADING_SPACE;
        let Some((below, (beside, space))) = labels else {
            let side = Size::new(
                icon.width + 2.0 * LONELY_ICON_PADDING,
                icon.height + 2.0 * LONELY_ICON_PADDING,
            );
            let width = side.width + RAIL_MARGIN * lerp(2.0, 1.0, t);
            let size = c.constrain(Size::new(width, side.height));
            let at = Point::new(RAIL_MARGIN, (size.height - side.height) / 2.0);
            return Self {
                size,
                indicator: Rect::from_origin_size(at, side),
                icon: at + Point::new(LONELY_ICON_PADDING, LONELY_ICON_PADDING),
                label: Point::ZERO,
            };
        };

        let y = lerp(ICON_PADDING[1], RAIL_BESIDE_PADDING, t.min(1.0));
        let indicator = Size::new(
            icon.width + (space + beside.width) * t + 2.0 * START,
            lerp(icon.height, icon.height.max(beside.height), t) + 2.0 * y,
        );
        let below_width = below.width.max(icon.width + 2.0 * START) + 2.0 * RAIL_MARGIN;
        let below_width = below_width.min(collapsed::CONTAINER_WIDTH);
        let below_height = indicator.height + rail_below::ICON_LABEL_SPACE + below.height;
        let wanted = Size::new(
            lerp(below_width, RAIL_MARGIN + indicator.width, t),
            lerp(below_height, indicator.height, t),
        );
        let size = c.constrain(wanted);
        let left = ((size.width - wanted.width) / 2.0).max(0.0) + RAIL_MARGIN;
        let top = (size.height - wanted.height) / 2.0;

        let indicator_top = top + (wanted.height - indicator.height) / 2.0 * (1.0 - shown);
        let icon_top = indicator_top + lerp(y, (wanted.height - icon.height) / 2.0, t);
        let label = if t < 0.5 {
            Point::new(
                left + (icon.width + 2.0 * START - below.width) / 2.0,
                icon_top + icon.height + y + rail_below::ICON_LABEL_SPACE,
            )
        } else {
            let x = START + icon.width + space - RAIL_MARGIN * (1.0 - t);
            Point::new(left + x * t, top + (wanted.height - beside.height) / 2.0)
        };
        Self {
            size,
            indicator: Rect::from_origin_size(Point::new(left, indicator_top), indicator),
            icon: Point::new(left + START, icon_top),
            label,
        }
    }

    fn place(&self, cx: &mut MeasureCx<'_>) {
        let width = self.size.width;
        for (id, at) in [(ICON, self.icon), (LABEL_BELOW, self.label), (LABEL_BESIDE, self.label)] {
            if let Some(part) = cx.find(id) {
                cx.place_start(part, at.x, at.y, width);
            }
        }
        if let Some(badge) = cx.find(BADGE) {
            let size = cx.size(badge);
            let icon = cx.find(ICON).map_or(Size::ZERO, |icon| cx.size(icon));
            let at = corner(size, Rect::from_origin_size(self.icon, icon));
            cx.place_start(badge, at.x.min(width - size.width), at.y.max(0.0), width);
        }
    }
}
