use std::rc::Rc;

use material3_tokens::{assist_chip, chips, filter_chip, input_chip, suggestion_chip};
use material3_ui::{
    Anim, Color, Constraints, Interaction, MeasureCx, Modifier, Role, Row, Semantics, Shape, Size,
    Ui,
};

use crate::button::{ButtonShapes, button_shape, toggling_click};
use crate::color::ColorScheme;
use crate::icon::{IconSource, ToIcon};
use crate::setters::{Slot, setters, slots};
use crate::surface::{Elevation, Surface};
use crate::text::Text;
use crate::theme::{Content, Material, Theme};

/// The shapes of a [`Chip`] in its states. The chip morphs from one to the other.
pub type ChipShapes = ButtonShapes;

/// The purpose of a [`Chip`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipKind {
    /// A shortcut to an action that fits the content, such as adding an event to the calendar.
    Assist,
    /// A suggested input, such as a possible answer to a message.
    Suggestion,
    /// A filter for the content, which can be on or off.
    Filter,
    /// Something that the user has entered, such as the recipient of a message.
    Input,
}

/// The colors of a [`Chip`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the border. A transparent color means no border.
    pub border: Color,
    /// The color of the label.
    pub label: Color,
    /// The color of the icon in front of the label.
    pub leading_icon: Color,
    /// The color of the icon behind the label.
    pub trailing_icon: Color,
    /// The color of the container if the chip is selected.
    pub selected_container: Color,
    /// The color of the border if the chip is selected.
    pub selected_border: Color,
    /// The color of the label if the chip is selected.
    pub selected_label: Color,
    /// The color of the icon in front of the label if the chip is selected.
    pub selected_leading_icon: Color,
    /// The color of the icon behind the label if the chip is selected.
    pub selected_trailing_icon: Color,
    /// The color of the container if the chip is disabled.
    pub disabled_container: Color,
    /// The color of the border if the chip is disabled.
    pub disabled_border: Color,
    /// The color of the label if the chip is disabled.
    pub disabled_label: Color,
    /// The color of the icon in front of the label if the chip is disabled.
    pub disabled_leading_icon: Color,
    /// The color of the icon behind the label if the chip is disabled.
    pub disabled_trailing_icon: Color,
    /// The color of the container if the chip is disabled and selected.
    pub disabled_selected_container: Color,
    /// The color of the border if the chip is disabled and selected.
    pub disabled_selected_border: Color,
}

impl ChipColors {
    fn pick(&self, enabled: bool, selected: bool) -> [Color; 5] {
        let (label, leading, trailing) = if !enabled {
            (self.disabled_label, self.disabled_leading_icon, self.disabled_trailing_icon)
        } else if selected {
            (self.selected_label, self.selected_leading_icon, self.selected_trailing_icon)
        } else {
            (self.label, self.leading_icon, self.trailing_icon)
        };
        let (container, border) = match (enabled, selected) {
            (true, false) => (self.container, self.border),
            (true, true) => (self.selected_container, self.selected_border),
            (false, false) => (self.disabled_container, self.disabled_border),
            (false, true) => (self.disabled_selected_container, self.disabled_selected_border),
        };
        [container, border, label, leading, trailing]
    }
}

impl ChipKind {
    /// Returns the colors of this kind in the color scheme `c`.
    ///
    /// `elevated` selects the colors of chips with a shadow.
    pub fn colors(self, c: &ColorScheme, elevated: bool) -> ChipColors {
        use filter_chip as t;
        let faded = |key, opacity| c.get(key).with_alpha(opacity);
        let filter = ChipColors {
            container: Color::TRANSPARENT,
            border: c.get(t::FLAT_UNSELECTED_OUTLINE_COLOR),
            label: c.get(t::UNSELECTED_LABEL_TEXT_COLOR),
            leading_icon: c.get(chips::UNSELECTED_LEADING_ICON_COLOR),
            trailing_icon: c.get(t::UNSELECTED_TRAILING_ICON_COLOR),
            selected_container: c.get(t::FLAT_SELECTED_CONTAINER_COLOR),
            selected_border: Color::TRANSPARENT,
            selected_label: c.get(t::SELECTED_LABEL_TEXT_COLOR),
            selected_leading_icon: c.get(t::SELECTED_LEADING_ICON_COLOR),
            selected_trailing_icon: c.get(t::SELECTED_TRAILING_ICON_COLOR),
            disabled_container: Color::TRANSPARENT,
            disabled_border: faded(
                t::FLAT_DISABLED_UNSELECTED_OUTLINE_COLOR,
                t::FLAT_DISABLED_UNSELECTED_OUTLINE_OPACITY,
            ),
            disabled_label: faded(t::DISABLED_LABEL_TEXT_COLOR, t::DISABLED_LABEL_TEXT_OPACITY),
            disabled_leading_icon: faded(
                t::DISABLED_LEADING_ICON_COLOR,
                t::DISABLED_LEADING_ICON_OPACITY,
            ),
            disabled_trailing_icon: faded(
                t::DISABLED_TRAILING_ICON_COLOR,
                t::DISABLED_TRAILING_ICON_OPACITY,
            ),
            disabled_selected_container: faded(
                t::FLAT_DISABLED_SELECTED_CONTAINER_COLOR,
                t::FLAT_DISABLED_SELECTED_CONTAINER_OPACITY,
            ),
            disabled_selected_border: Color::TRANSPARENT,
        };
        let colors = match self {
            Self::Assist => ChipColors {
                label: c.get(assist_chip::LABEL_TEXT_COLOR),
                leading_icon: c.get(assist_chip::ICON_COLOR),
                trailing_icon: c.get(assist_chip::ICON_COLOR),
                ..filter
            },
            Self::Suggestion => ChipColors {
                leading_icon: c.get(suggestion_chip::LEADING_ICON_COLOR),
                trailing_icon: c.get(suggestion_chip::LEADING_ICON_COLOR),
                ..filter
            },
            Self::Filter => filter,
            Self::Input => ChipColors {
                selected_leading_icon: c.get(input_chip::SELECTED_LEADING_ICON_COLOR),
                ..filter
            },
        };
        if !elevated {
            return colors;
        }
        ChipColors {
            container: c.get(t::ELEVATED_UNSELECTED_CONTAINER_COLOR),
            border: Color::TRANSPARENT,
            disabled_container: faded(
                t::ELEVATED_DISABLED_CONTAINER_COLOR,
                t::ELEVATED_DISABLED_CONTAINER_OPACITY,
            ),
            disabled_border: Color::TRANSPARENT,
            ..colors
        }
    }

    fn can_be_selected(self) -> bool {
        matches!(self, Self::Filter | Self::Input)
    }

    fn shapes(self, theme: &Theme) -> ChipShapes {
        if self.can_be_selected() {
            ChipShapes {
                rest: theme.corners(chips::UNSELECTED_SHAPE),
                pressed: theme.corners(chips::PRESSED_SHAPE),
                checked: theme.corners(chips::SELECTED_SHAPE),
            }
        } else {
            let corners = theme.corners(assist_chip::CONTAINER_SHAPE);
            ChipShapes { rest: corners, pressed: corners, checked: corners }
        }
    }
}

fn elevation(kind: ChipKind, elevated: bool, selected: bool) -> Elevation {
    use filter_chip as t;
    if elevated {
        Elevation {
            rest: t::ELEVATED_CONTAINER_ELEVATION,
            pressed: t::ELEVATED_PRESSED_CONTAINER_ELEVATION,
            focused: t::ELEVATED_FOCUS_CONTAINER_ELEVATION,
            hovered: t::ELEVATED_HOVER_CONTAINER_ELEVATION,
            dragged: t::DRAGGED_CONTAINER_ELEVATION,
            disabled: t::ELEVATED_DISABLED_CONTAINER_ELEVATION,
        }
    } else {
        let hovered = if kind == ChipKind::Filter && selected {
            t::FLAT_SELECTED_HOVER_CONTAINER_ELEVATION
        } else {
            t::FLAT_UNSELECTED_HOVER_CONTAINER_ELEVATION
        };
        Elevation {
            hovered,
            dragged: t::DRAGGED_CONTAINER_ELEVATION,
            ..Elevation::flat(t::FLAT_CONTAINER_ELEVATION)
        }
    }
}

const GAP: f32 = 8.0;

const LEADING: u32 = 0;
const LABEL: u32 = 1;
const TRAILING: u32 = 2;

/// A small element for an action, a filter or an input.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_on = ui.remember(|| false);
/// Chip::filter("Vegetarian", is_on.get())
///     .leading_icon(is_on.get().then_some(icons::CHECK))
///     .on_change(move |on| is_on.set(on))
///     .show(ui);
/// Chip::assist("Add to calendar").leading_icon(icons::EVENT).show(ui);
/// # }
/// ```
#[doc(alias = "AssistChip")]
#[doc(alias = "SuggestionChip")]
#[doc(alias = "FilterChip")]
#[doc(alias = "InputChip")]
#[must_use = "call `show` to add the chip"]
pub struct Chip<'a> {
    kind: ChipKind,
    label: Rc<str>,
    selected: bool,
    elevated: bool,
    leading: Option<Slot<'a>>,
    leading_icon: Option<IconSource>,
    avatar: Option<Slot<'a>>,
    trailing: Option<Slot<'a>>,
    trailing_icon: Option<IconSource>,
    modifier: Modifier,
    enabled: bool,
    interaction: Option<Interaction>,
    on_click: Option<Rc<dyn Fn()>>,
    on_change: Option<Rc<dyn Fn(bool)>>,
    colors: Option<ChipColors>,
    shapes: Option<ChipShapes>,
    gap: Option<f32>,
}

impl<'a> Chip<'a> {
    fn new(kind: ChipKind, label: Rc<str>, selected: bool) -> Self {
        Self {
            kind,
            label,
            selected,
            elevated: false,
            leading: None,
            leading_icon: None,
            avatar: None,
            trailing: None,
            trailing_icon: None,
            modifier: Modifier::new(),
            enabled: true,
            interaction: None,
            on_click: None,
            on_change: None,
            colors: None,
            shapes: None,
            gap: None,
        }
    }

    /// Creates a chip for an action. See [`ChipKind::Assist`].
    pub fn assist(label: impl Into<Rc<str>>) -> Self {
        Self::new(ChipKind::Assist, label.into(), false)
    }

    /// Creates a chip for a suggested input. See [`ChipKind::Suggestion`].
    pub fn suggestion(label: impl Into<Rc<str>>) -> Self {
        Self::new(ChipKind::Suggestion, label.into(), false)
    }

    /// Creates a chip for a filter that is on or off. See [`ChipKind::Filter`].
    pub fn filter(label: impl Into<Rc<str>>, selected: bool) -> Self {
        Self::new(ChipKind::Filter, label.into(), selected)
    }

    /// Creates a chip for something that the user has entered. See [`ChipKind::Input`].
    pub fn input(label: impl Into<Rc<str>>, selected: bool) -> Self {
        Self::new(ChipKind::Input, label.into(), selected)
    }

    setters!(modifier enabled interaction on_click on_change);

    slots! {
        /// Sets the content in front of the label. It takes precedence over
        /// [`leading_icon`](Self::leading_icon).
        leading
        /// Sets a picture in front of the label, which is cut to a circle. Its usual size is 24 dp.
        ///
        /// It takes precedence over [`leading`](Self::leading).
        avatar
        /// Sets the content behind the label. It takes precedence over
        /// [`trailing_icon`](Self::trailing_icon).
        trailing
    }

    /// Sets the icon in front of the label.
    pub fn leading_icon(mut self, icon: impl ToIcon) -> Self {
        self.leading_icon = icon.to_icon();
        self
    }

    /// Sets the icon behind the label.
    pub fn trailing_icon(mut self, icon: impl ToIcon) -> Self {
        self.trailing_icon = icon.to_icon();
        self
    }

    /// Gives the chip a container with a shadow instead of a border.
    #[doc(alias = "ElevatedAssistChip")]
    #[doc(alias = "ElevatedFilterChip")]
    #[doc(alias = "ElevatedSuggestionChip")]
    pub fn elevated(mut self) -> Self {
        self.elevated = true;
        self
    }

    /// Sets the colors. By default they follow from the theme and the kind.
    pub fn colors(mut self, colors: ChipColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shapes of the states. By default they follow from the theme and the kind.
    pub fn shapes(mut self, shapes: ChipShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    /// Sets the space between the label and what is next to it, in dp.
    ///
    /// The default is 4 for filters and inputs, and 8 for the other kinds.
    pub fn spaced(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Adds the chip to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let label = self.label.clone();
        ui.component(|ui| {
            self.build(ui, None, |ui, modifier| Text::new(label).modifier(modifier).show(ui));
        });
    }

    /// Adds the chip with your own content instead of the label.
    ///
    /// The label is then only the name for screen readers.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let name = self.label.clone();
        ui.component(|ui| {
            self.build(ui, Some(name), |ui, modifier| {
                Row::new().modifier(modifier).show(ui, content);
            });
        });
    }

    fn build(
        self,
        ui: &mut Ui<'_>,
        name: Option<Rc<str>>,
        label: impl FnOnce(&mut Ui<'_>, Modifier),
    ) {
        let theme = ui.theme();
        let Self { kind, selected, enabled, elevated, .. } = self;
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());

        let colors = self.colors.unwrap_or_else(|| kind.colors(&theme.colors, elevated));
        let [container, border, color, leading_color, trailing_color] =
            colors.pick(enabled, selected);
        let shapes = self.shapes.unwrap_or_else(|| kind.shapes(&theme));
        let shape = button_shape(ui, shapes, theme.motion.fast_spatial, interaction, selected);
        let elevation = elevation(kind, elevated, selected).animate(ui, enabled, interaction);
        let mut semantics = if kind.can_be_selected() {
            Semantics::role(Role::Checkbox).toggled(selected)
        } else {
            Semantics::role(Role::Button)
        };
        semantics.label = name;
        let mut surface = Surface::new()
            .modifier(self.modifier)
            .color(container)
            .content_color(color)
            .shape(shape)
            .elevation(elevation)
            .enabled(enabled)
            .interaction(interaction)
            .semantics(semantics)
            .click(toggling_click(self.on_change.map(|f| (selected, f)), self.on_click));
        if border.a > 0.0 {
            surface = surface.border(filter_chip::FLAT_UNSELECTED_OUTLINE_WIDTH, border);
        }
        let (modifier, color) = surface.decorate(ui);

        let text = Content {
            color,
            style: theme.style(filter_chip::LABEL_TEXT_FONT),
            icon_size: chips::LEADING_ICON_SIZE,
        };
        let has_avatar = self.avatar.is_some();
        let leading = End {
            content: self.avatar.or(self.leading),
            icon: self.leading_icon,
            ambient: Content {
                color: if has_avatar { text.color.clone() } else { leading_color.into() },
                icon_size: if has_avatar { chips::AVATAR_SIZE } else { chips::LEADING_ICON_SIZE },
                ..text.clone()
            },
            modifier: if has_avatar {
                let alpha = if enabled { 1.0 } else { input_chip::DISABLED_AVATAR_OPACITY };
                Modifier::new().alpha(alpha).clip(Shape::PILL)
            } else {
                Modifier::new()
            },
            id: LEADING,
        };
        let trailing = End {
            content: self.trailing,
            icon: self.trailing_icon,
            ambient: Content {
                color: trailing_color.into(),
                icon_size: chips::TRAILING_ICON_SIZE,
                ..text.clone()
            },
            modifier: Modifier::new(),
            id: TRAILING,
        };
        let shown = [&leading, &trailing]
            .map(|end| ui.animate(end.is_there() as u8 as f32, theme.motion.fast_spatial));
        let layout = Metrics {
            edge: match kind {
                ChipKind::Input => chips::INPUT_PADDING_LEADING,
                _ => chips::FILTER_PADDING_LEADING,
            },
            leading: if has_avatar {
                chips::PADDING_LEADING_WITH_AVATAR
            } else {
                chips::PADDING_LEADING_WITH_LEADING_ICON
            },
            trailing: chips::PADDING_TRAILING,
            gap: self.gap.unwrap_or(if kind.can_be_selected() {
                chips::GAP_HORIZONTAL
            } else {
                GAP
            }),
        };
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            layout.measure(cx, c, shown.map(material3_ui::Anim::get))
        };
        ui.layout(modifier, measure, |ui| {
            ui.provide(text, |ui| {
                leading.show(ui, shown[0]);
                label(ui, Modifier::new().layout_id(LABEL));
                trailing.show(ui, shown[1]);
            });
        });
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    edge: f32,
    leading: f32,
    trailing: f32,
    gap: f32,
}

impl Metrics {
    fn measure(
        self,
        cx: &mut MeasureCx<'_>,
        c: Constraints,
        [leading, trailing]: [f32; 2],
    ) -> Size {
        let mix = |from: f32, to: f32, t: f32| from + (to - from) * t;
        let shift = (GAP - self.gap) * trailing * (1.0 - leading);
        let gaps = [
            cx.round(mix(self.edge - self.leading, self.gap, leading) - shift),
            cx.round(mix(self.edge - self.trailing, self.gap, trailing) + shift),
        ];
        let insets = [cx.round(self.leading), cx.round(self.trailing)];
        let ends = [LEADING, TRAILING].map(|id| cx.find(id).map(|i| (i, cx.measure(i, c.loose()))));
        let widths = ends.map(|end| end.map_or(0.0, |(_, size)| size.width));

        let start = insets[0] + widths[0] + gaps[0];
        let end = gaps[1] + widths[1] + insets[1];
        let label = cx.find(LABEL).expect("always there");
        let text = cx.measure(label, c.loose().shrink(start + end, 0.0));
        let tallest = ends.iter().flatten().fold(text.height, |h, (_, size)| h.max(size.height));
        let size = c.constrain(Size::new(start + text.width + end, tallest.max(chips::HEIGHT)));

        let mut place = |child: usize, x: f32| {
            let y = (size.height - cx.size(child).height) / 2.0;
            cx.place_start(child, x, y, size.width);
        };
        place(label, start);
        if let Some((child, _)) = ends[0] {
            place(child, insets[0]);
        }
        if let Some((child, _)) = ends[1] {
            place(child, size.width - insets[1] - widths[1]);
        }
        size
    }
}

struct End<'a> {
    content: Option<Slot<'a>>,
    icon: Option<IconSource>,
    ambient: Content,
    modifier: Modifier,
    id: u32,
}

impl End<'_> {
    fn is_there(&self) -> bool {
        self.content.is_some() || self.icon.is_some()
    }

    fn show(self, ui: &mut Ui<'_>, width: Anim<f32>) {
        let (motion, visible) = (ui.theme().motion, self.is_there());
        let alpha = ui.animate(visible as u8 as f32, motion.default_effects);
        let last = ui.remember(|| None);
        if self.icon.is_some() {
            last.set(self.icon);
        }
        ui.presence(visible, motion.fast_spatial, motion.fast_spatial, |ui, _| {
            let is_trailing = self.id == TRAILING;
            let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
                let size = cx.measure(0, c);
                let width = cx.round(size.width * width.get().max(0.0));
                let x = if is_trailing { width - size.width } else { 0.0 };
                cx.place_start(0, x, 0.0, width);
                Size::new(width, size.height)
            };
            let modifier = Modifier::new().layout_id(self.id).clip(Shape::RECT).alpha(alpha);
            ui.layout(modifier, measure, |ui| {
                ui.stack(self.modifier, |ui| {
                    ui.provide(self.ambient, |ui| match (self.content, last.peek()) {
                        (Some(content), _) => content(ui),
                        (None, icon) => ui.icon(icon),
                    });
                });
            });
        });
    }
}
