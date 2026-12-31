use std::rc::Rc;

use material3_tokens::{ColorKey, TypeKey, list, reorder_list};
use material3_ui::{
    Axis, Color, Constraints, Corners, Cross, Insets, Interaction, Intrinsic, MeasureCx, Modifier,
    Role, Semantics, Shape, Size, Ui, Val,
};

use crate::button::{Toggling, toggling_click};
use crate::color::ColorScheme;
use crate::icon::ToIcon;
use crate::ripple::morph;
use crate::setters::{Slot, setters, slots};
use crate::surface::{Elevation, Surface};
use crate::text::Text;
use crate::theme::{Content, Material, Theme};

const PADDING: Insets = Insets::new(
    list::ITEM_LEADING_SPACE,
    list::ITEM_TOP_SPACE,
    list::ITEM_TRAILING_SPACE,
    list::ITEM_BOTTOM_SPACE,
);
const TALL: f32 = (list::ITEM_TWO_LINE_CONTAINER_HEIGHT + list::ITEM_THREE_LINE_CONTAINER_HEIGHT)
    / 2.0
    - list::ITEM_TOP_SPACE
    - list::ITEM_BOTTOM_SPACE;
const ONE_LINE: f32 = 30.0;

const LEADING: u32 = 0;
const TRAILING: u32 = 1;
const OVERLINE: u32 = 2;
const HEADLINE: u32 = 3;
const SUPPORTING: u32 = 4;

/// The colors of the parts of a [`ListItem`] in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListItemPalette {
    /// The color of the container.
    pub container: Color,
    /// The color of the headline.
    pub headline: Color,
    /// The color of the content in front of the text.
    pub leading: Color,
    /// The color of the content behind the text.
    pub trailing: Color,
    /// The color of the text above the headline.
    pub overline: Color,
    /// The color of the text below the headline.
    pub supporting: Color,
}

/// The colors of a [`ListItem`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListItemColors {
    /// The colors if no other state applies.
    pub rest: ListItemPalette,
    /// The colors if the item is selected or on.
    pub selected: ListItemPalette,
    /// The colors while the item is dragged.
    pub dragged: ListItemPalette,
    /// The colors if the item is disabled.
    pub disabled: ListItemPalette,
}

impl ListItemColors {
    /// Returns the default colors.
    pub fn new(colors: &ColorScheme) -> Self {
        Self::on(colors, list::ITEM_CONTAINER_COLOR)
    }

    /// Returns the default colors of items with [`ListItem::segment`].
    pub fn segmented(colors: &ColorScheme) -> Self {
        Self::on(colors, list::ITEM_SEGMENTED_CONTAINER_COLOR)
    }

    fn on(c: &ColorScheme, container: ColorKey) -> Self {
        let faded = |key, opacity| c.get(key).with_alpha(opacity);
        Self {
            rest: ListItemPalette {
                container: c.get(container),
                headline: c.get(list::ITEM_LABEL_TEXT_COLOR),
                leading: c.get(list::ITEM_LEADING_ICON_COLOR),
                trailing: c.get(list::ITEM_TRAILING_ICON_COLOR),
                overline: c.get(list::ITEM_OVERLINE_COLOR),
                supporting: c.get(list::ITEM_SUPPORTING_TEXT_COLOR),
            },
            selected: ListItemPalette {
                container: c.get(list::ITEM_SELECTED_CONTAINER_COLOR),
                headline: c.get(list::ITEM_SELECTED_LABEL_TEXT_COLOR),
                leading: c.get(list::ITEM_SELECTED_LEADING_ICON_COLOR),
                trailing: c.get(list::ITEM_SELECTED_TRAILING_ICON_COLOR),
                overline: c.get(list::ITEM_SELECTED_OVERLINE_COLOR),
                supporting: c.get(list::ITEM_SELECTED_SUPPORTING_TEXT_COLOR),
            },
            dragged: ListItemPalette {
                container: c.get(reorder_list::ITEM_CONTAINER_COLOR),
                headline: c.get(reorder_list::ITEM_LABEL_TEXT_COLOR),
                leading: c.get(reorder_list::ITEM_LEADING_ICON_COLOR),
                trailing: c.get(reorder_list::ITEM_TRAILING_ICON_COLOR),
                overline: c.get(reorder_list::ITEM_OVERLINE_COLOR),
                supporting: c.get(reorder_list::ITEM_SUPPORTING_TEXT_COLOR),
            },
            disabled: ListItemPalette {
                container: c.get(container),
                headline: faded(
                    list::ITEM_DISABLED_LABEL_TEXT_COLOR,
                    list::ITEM_DISABLED_LABEL_TEXT_OPACITY,
                ),
                leading: faded(
                    list::ITEM_DISABLED_LEADING_ICON_COLOR,
                    list::ITEM_DISABLED_LEADING_ICON_OPACITY,
                ),
                trailing: faded(
                    list::ITEM_DISABLED_TRAILING_ICON_COLOR,
                    list::ITEM_DISABLED_TRAILING_ICON_OPACITY,
                ),
                overline: faded(
                    list::ITEM_DISABLED_OVERLINE_COLOR,
                    list::ITEM_DISABLED_OVERLINE_OPACITY,
                ),
                supporting: faded(
                    list::ITEM_DISABLED_SUPPORTING_TEXT_COLOR,
                    list::ITEM_DISABLED_SUPPORTING_TEXT_OPACITY,
                ),
            },
        }
    }
}

/// The shapes of a [`ListItem`] in its states. The item morphs from one to the other.
///
/// If several states apply, the order is pressed, dragged, selected, focused, hovered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListItemShapes {
    /// The shape if no other state applies.
    pub rest: Corners,
    /// The shape if the item is selected or on.
    pub selected: Corners,
    /// The shape while the item is pressed.
    pub pressed: Corners,
    /// The shape while the item has the keyboard focus.
    pub focused: Corners,
    /// The shape while the mouse is over the item.
    pub hovered: Corners,
    /// The shape while the item is dragged.
    pub dragged: Corners,
}

impl ListItemShapes {
    /// Returns the default shapes in the given theme.
    pub fn new(theme: &Theme) -> Self {
        Self {
            rest: theme.corners(list::ITEM_CONTAINER_EXPRESSIVE_SHAPE),
            selected: theme.corners(list::ITEM_SELECTED_CONTAINER_EXPRESSIVE_SHAPE),
            pressed: theme.corners(list::ITEM_PRESSED_CONTAINER_EXPRESSIVE_SHAPE),
            focused: theme.corners(list::ITEM_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE),
            hovered: theme.corners(list::ITEM_HOVERED_CONTAINER_EXPRESSIVE_SHAPE),
            dragged: theme.corners(reorder_list::ITEM_SHAPE),
        }
    }
}

/// A row in a list, with a headline and optional content around it.
///
/// It is as wide as its space, and at least 56, 72 or 88 dp high for one, two or three lines of
/// text.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// ListItem::new("Storage")
///     .supporting("12 GB of 128 GB used")
///     .leading_icon(icons::STORAGE)
///     .trailing_icon(icons::CHEVRON_RIGHT)
///     .on_click(|| println!("open the storage settings"))
///     .show(ui);
/// # }
/// ```
#[doc(alias = "SegmentedListItem")]
#[must_use = "call `show` to add the item"]
pub struct ListItem<'a> {
    headline: Text,
    overline: Option<Text>,
    supporting: Option<Text>,
    leading: Option<Slot<'a>>,
    trailing: Option<Slot<'a>>,
    toggle: Option<Toggling>,
    selected: Option<bool>,
    on_click: Option<Rc<dyn Fn()>>,
    on_long_click: Option<Rc<dyn Fn()>>,
    long_click_label: Option<Rc<str>>,
    enabled: bool,
    modifier: Modifier,
    interaction: Option<Interaction>,
    segment: Option<(usize, usize)>,
    color: Option<Color>,
    colors: Option<ListItemColors>,
    shapes: Option<ListItemShapes>,
    elevation: Elevation,
    align: Option<Cross>,
    padding: Option<Insets>,
}

impl<'a> ListItem<'a> {
    /// The usual space between items with [`ListItem::segment`], in dp.
    pub const SEGMENT_GAP: f32 = list::SEGMENTED_GAP;

    /// Creates an item with a headline.
    pub fn new(headline: impl Into<Text>) -> Self {
        Self {
            headline: headline.into(),
            overline: None,
            supporting: None,
            leading: None,
            trailing: None,
            toggle: None,
            selected: None,
            on_click: None,
            on_long_click: None,
            long_click_label: None,
            enabled: true,
            modifier: Modifier::new(),
            interaction: None,
            segment: None,
            color: None,
            colors: None,
            shapes: None,
            elevation: Elevation {
                dragged: list::ITEM_DRAGGED_CONTAINER_ELEVATION,
                ..Elevation::flat(list::ITEM_CONTAINER_ELEVATION)
            },
            align: None,
            padding: None,
        }
    }

    setters!(modifier enabled interaction on_click on_long_click);

    /// Sets the text above the headline.
    pub fn overline(mut self, text: impl Into<Text>) -> Self {
        self.overline = Some(text.into());
        self
    }

    /// Sets the text below the headline.
    pub fn supporting(mut self, text: impl Into<Text>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    slots! {
        /// Sets the content in front of the text. It replaces [`leading_icon`](Self::leading_icon).
        leading
        /// Sets the content behind the text. It replaces [`trailing_icon`](Self::trailing_icon).
        trailing
    }

    /// Sets the icon in front of the text. It replaces [`leading`](Self::leading).
    pub fn leading_icon(self, icon: impl ToIcon) -> Self {
        let icon = icon.to_icon();
        self.leading(move |ui| ui.icon(icon))
    }

    /// Sets the icon behind the text. It replaces [`trailing`](Self::trailing).
    pub fn trailing_icon(self, icon: impl ToIcon) -> Self {
        let icon = icon.to_icon();
        self.trailing(move |ui| ui.icon(icon))
    }

    /// Makes the item switch between on and off.
    ///
    /// `checked` is the current state. `on_change` receives the new state when the item is clicked,
    /// before the function of [`on_click`](Self::on_click) runs.
    pub fn toggle(mut self, checked: bool, on_change: impl Fn(bool) + 'static) -> Self {
        self.toggle = Some((checked, Rc::new(on_change)));
        self
    }

    /// Marks the item as one choice out of several, and says whether it is the selected one.
    ///
    /// Screen readers announce it like a radio button. [`toggle`](Self::toggle) takes precedence.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Makes the item number `index`, counted from 0, in a group of `count` items.
    ///
    /// The group has a container of its own, with round corners at its first and its last item.
    /// Place the items [`ListItem::SEGMENT_GAP`] apart.
    pub fn segment(mut self, index: usize, count: usize) -> Self {
        self.segment = Some((index, count));
        self
    }

    /// Sets the color of the container. Selected and dragged items keep the color of their state.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: ListItemColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shapes of the states. By default they follow from the theme.
    pub fn shapes(mut self, shapes: ListItemShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    /// Sets the height of the shadow in dp, or an [`Elevation`] of which `rest` and `dragged`
    /// apply.
    ///
    /// The default is 0 dp, and 8 dp while the item is dragged.
    pub fn elevation(mut self, elevation: impl Into<Elevation>) -> Self {
        self.elevation = elevation.into();
        self
    }

    /// Sets the vertical alignment. By default the content is centered, and at the top of tall
    /// items.
    pub fn align(mut self, align: Cross) -> Self {
        self.align = Some(align);
        self
    }

    /// Sets the space around the content.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Adds the item to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let headline = self.headline.clone();
        ui.component(|ui| self.build(ui, None, |ui, part| headline.modifier(part).show(ui)));
    }

    /// Adds the item with your own content instead of the headline.
    ///
    /// The headline is then only the name for screen readers.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let name = Some(self.headline.text.clone());
        ui.component(|ui| self.build(ui, name, |ui, part| ui.stack(part, content)));
    }

    fn build(
        self,
        ui: &mut Ui<'_>,
        name: Option<Rc<str>>,
        headline: impl FnOnce(&mut Ui<'_>, Modifier),
    ) {
        let theme = ui.theme();
        let motion = theme.motion;
        let enabled = self.enabled;
        let selected = self.toggle.as_ref().map_or(self.selected == Some(true), |t| t.0);
        let mut semantics = match (&self.toggle, self.selected) {
            (Some(_), _) => Semantics::role(Role::Checkbox).toggled(selected),
            (None, Some(_)) => Semantics::role(Role::RadioButton).selected(selected),
            (None, None) => Semantics::role(Role::ListItem),
        };
        semantics.label = name;
        let on_click = toggling_click(self.toggle, self.on_click);
        let interactive = on_click.is_some() || self.on_long_click.is_some();

        let mut shapes = self.shapes.unwrap_or_else(|| ListItemShapes::new(&theme));
        if let Some((index, count)) = self.segment {
            let outer = theme.corners(list::CONTAINER_SHAPE);
            let end = |is_end| if is_end { outer } else { shapes.rest };
            shapes.rest = Corners::ends(end(index == 0), end(index >= count.saturating_sub(1)));
        }
        let mut colors = self.colors.unwrap_or_else(|| match self.segment {
            Some(_) => ListItemColors::segmented(&theme.colors),
            None => ListItemColors::new(&theme.colors),
        });
        if let Some(color) = self.color {
            (colors.rest.container, colors.disabled.container) = (color, color);
        }
        let colors = Rc::new(colors);

        let mut surface = Surface::new().modifier(self.modifier).enabled(enabled);
        let mut states = None;
        if interactive {
            let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
            let on = ui.animate(selected as u8 as f32, motion.default_effects);
            let off = ui.animate(!enabled as u8 as f32, motion.default_effects);
            let [tint, lift] = [0, 1].map(|_| ui.anim(0.0));
            states = Some([on, tint, off]);
            if self.interaction.is_some() {
                ui.watch(move || {
                    let dragged = interaction.is_dragged() as u8 as f32;
                    tint.animate_to(dragged, motion.default_effects);
                    lift.animate_to(dragged, motion.fast_spatial);
                });
            }
            let Elevation { rest, dragged, .. } = self.elevation;
            let elevation = Val::new(move || rest + (dragged - rest) * lift.get());
            let height = elevation.clone().map(|elevation| (elevation > 0.0) as u8 as f32);
            let shape = morph(ui, motion.fast_spatial, move || {
                if interaction.is_pressed() {
                    shapes.pressed
                } else if interaction.is_dragged() {
                    shapes.dragged
                } else if selected {
                    shapes.selected
                } else if interaction.is_focus_visible() {
                    shapes.focused
                } else if interaction.is_hovered() {
                    shapes.hovered
                } else {
                    shapes.rest
                }
            });
            surface = surface
                .modifier(Modifier::new().z_index(height))
                .shape(shape)
                .elevation(elevation)
                .interaction(interaction)
                .click(on_click)
                .long_click(self.on_long_click, self.long_click_label);
        } else {
            let shape = if selected { shapes.selected } else { shapes.rest };
            surface = surface.shape(Shape::Corners(shape)).elevation(self.elevation.rest);
            semantics.disabled = !enabled;
        }

        let color = |part: fn(&ListItemPalette) -> Color| -> Val<Color> {
            let Some([on, tint, off]) = states else {
                return match (enabled, selected) {
                    (false, _) => part(&colors.disabled),
                    (true, true) => part(&colors.selected),
                    (true, false) => part(&colors.rest),
                }
                .into();
            };
            let colors = colors.clone();
            Val::new(move || {
                part(&colors.rest)
                    .lerp(part(&colors.selected), on.get())
                    .lerp(part(&colors.dragged), tint.get())
                    .lerp(part(&colors.disabled), off.get())
            })
        };
        let icon_size = ui.icon_size();
        let content = |part, font: TypeKey| Content {
            color: color(part),
            style: theme.style(font),
            icon_size,
        };
        let (modifier, _) = surface
            .color(color(|colors| colors.container))
            .content_color(color(|colors| colors.headline))
            .semantics(semantics)
            .decorate(ui);

        const GAP: f32 = list::ITEM_BETWEEN_SPACE;
        let part = |id: u32| Modifier::new().layout_id(id);
        let side = |space: f32| if theme.precise_pointer { 12.0 } else { space };
        let usual = Insets { top: side(PADDING.top), bottom: side(PADDING.bottom), ..PADDING };
        let (padding, align) = (self.padding.unwrap_or(usual), self.align);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| arrange(cx, c, padding, align);
        ui.layout(modifier, measure, |ui| {
            if let Some(leading) = self.leading {
                let look = content(|colors| colors.leading, list::ITEM_LEADING_AVATAR_LABEL_FONT);
                let modifier = part(LEADING).padding(Insets { end: GAP, ..Insets::ZERO });
                ui.provide(look, |ui| {
                    ui.with_touch_space(padding.start + GAP, |ui| ui.stack(modifier, leading));
                });
            }
            if let Some(overline) = self.overline {
                let look = content(|colors| colors.overline, list::ITEM_OVERLINE_FONT);
                ui.provide(look, |ui| overline.modifier(part(OVERLINE)).show(ui));
            }
            let look = content(|colors| colors.headline, list::ITEM_LABEL_TEXT_FONT);
            ui.provide(look, |ui| headline(ui, part(HEADLINE)));
            if let Some(supporting) = self.supporting {
                let look = content(|colors| colors.supporting, list::ITEM_SUPPORTING_TEXT_FONT);
                ui.provide(look, |ui| supporting.modifier(part(SUPPORTING)).show(ui));
            }
            if let Some(trailing) = self.trailing {
                let look =
                    content(|colors| colors.trailing, list::ITEM_TRAILING_SUPPORTING_TEXT_FONT);
                let modifier = part(TRAILING).padding(Insets { start: GAP, ..Insets::ZERO });
                ui.provide(look, |ui| {
                    ui.with_touch_space(GAP + padding.end, |ui| ui.stack(modifier, trailing));
                });
            }
        });
    }
}

fn arrange(cx: &mut MeasureCx<'_>, c: Constraints, padding: Insets, align: Option<Cross>) -> Size {
    let [start, top, end, bottom] =
        [padding.start, padding.top, padding.end, padding.bottom].map(|v| cx.round(v));
    let mut space = c.loose().shrink(start + end, top + bottom);

    let mut sides = [Size::ZERO; 2];
    for (id, size) in [LEADING, TRAILING].into_iter().zip(&mut sides) {
        let Some(i) = cx.find(id) else { continue };
        *size = cx.measure(i, space);
        if cx.is_intrinsic() {
            let width = cx.intrinsic(i, Axis::Horizontal, Intrinsic::Max, f32::INFINITY);
            size.width = size.width.min(width);
        }
        space = space.shrink(size.width, 0.0);
    }
    let mut text = Size::ZERO;
    let mut lines = 0;
    for id in [OVERLINE, HEADLINE, SUPPORTING] {
        let Some(i) = cx.find(id) else { continue };
        let size = cx.measure(i, space);
        space = space.shrink(0.0, size.height);
        text = Size::new(text.width.max(size.width), text.height + size.height);
        lines += 1;
        let wraps = match cx.is_intrinsic() {
            true => size.height > ONE_LINE,
            false => cx.baseline(i) != cx.last_baseline(i),
        };
        lines += (id == SUPPORTING && wraps) as usize;
    }
    let [leading, trailing] = sides;

    let mut min_height = c.min_height;
    if min_height == 0.0 {
        min_height = cx.round(match lines {
            1 => list::ITEM_ONE_LINE_CONTAINER_HEIGHT,
            2 => list::ITEM_TWO_LINE_CONTAINER_HEIGHT,
            _ => list::ITEM_THREE_LINE_CONTAINER_HEIGHT,
        });
    }
    let width = if c.max_width.is_finite() {
        c.max_width
    } else {
        c.constrain_width(leading.width + text.width + trailing.width + start + end)
    };
    let height = leading.height.max(text.height).max(trailing.height) + top + bottom;
    let height = height.max(min_height).min(c.max_height);

    let inner = (height - top - bottom).max(0.0);
    let bias = match align {
        Some(Cross::Bias(bias)) => bias,
        None if inner < cx.round(TALL) => 0.0,
        _ => -1.0,
    };
    let at = |height: f32| top + (inner - height) / 2.0 * (1.0 + bias);
    if let Some(i) = cx.find(LEADING) {
        cx.place_start(i, start, at(leading.height), width);
    }
    let mut y = cx.round(at(text.height));
    for id in [OVERLINE, HEADLINE, SUPPORTING] {
        if let Some(i) = cx.find(id) {
            cx.place_start(i, start + leading.width, y, width);
            y += cx.size(i).height;
        }
    }
    if let Some(i) = cx.find(TRAILING) {
        cx.place_start(i, width - end - trailing.width, at(trailing.height), width);
    }
    Size::new(width, height)
}
