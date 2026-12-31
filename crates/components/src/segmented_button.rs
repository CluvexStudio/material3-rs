use std::rc::Rc;

use material3_icons as icons;
use material3_tokens::outlined_segmented_button as t;
use material3_ui::{
    Align, Axis, Color, Constraints, Corners, Insets, Interaction, Intrinsic, Layer, MeasureCx,
    Modifier, Motion, Point, Role, Semantics, Size, Ui, Val,
};

use crate::button::{Toggling, toggling_click};
use crate::color::ColorScheme;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::setters::setters;
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::{Content, Material};

const MIN_WIDTH: f32 = 58.0;
const PADDING: Insets = Insets::symmetric(12.0, 8.0);
const ICON_SPACE: f32 = 8.0;

const ICON: u32 = 0;
const LABEL: u32 = 1;

/// The colors of a [`SegmentedButton`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentedButtonColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the text and the icons.
    pub content: Color,
    /// The color of the border.
    pub border: Color,
    /// The color of the container if the segment is selected.
    pub selected_container: Color,
    /// The color of the text and the icons if the segment is selected.
    pub selected_content: Color,
    /// The color of the border if the segment is selected.
    pub selected_border: Color,
    /// The color of the container if the segment is disabled.
    pub disabled_container: Color,
    /// The color of the text and the icons if the segment is disabled.
    pub disabled_content: Color,
    /// The color of the border if the segment is disabled.
    pub disabled_border: Color,
    /// The color of the container if the segment is disabled and selected.
    pub disabled_selected_container: Color,
    /// The color of the text and the icons if the segment is disabled and selected.
    pub disabled_selected_content: Color,
    /// The color of the border if the segment is disabled and selected.
    pub disabled_selected_border: Color,
}

impl SegmentedButtonColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        let border = c.get(t::OUTLINE_COLOR);
        let disabled_content =
            c.get(t::DISABLED_LABEL_TEXT_COLOR).with_alpha(t::DISABLED_LABEL_TEXT_OPACITY);
        let disabled_border = border.with_alpha(t::DISABLED_OUTLINE_OPACITY);
        Self {
            container: Color::TRANSPARENT,
            content: c.get(t::UNSELECTED_LABEL_TEXT_COLOR),
            border,
            selected_container: c.get(t::SELECTED_CONTAINER_COLOR),
            selected_content: c.get(t::SELECTED_LABEL_TEXT_COLOR),
            selected_border: border,
            disabled_container: Color::TRANSPARENT,
            disabled_content,
            disabled_border,
            disabled_selected_container: c.get(t::SELECTED_CONTAINER_COLOR),
            disabled_selected_content: disabled_content,
            disabled_selected_border: disabled_border,
        }
    }

    fn pick(&self, enabled: bool, selected: bool) -> [Color; 3] {
        match (enabled, selected) {
            (true, false) => [self.container, self.content, self.border],
            (true, true) => [self.selected_container, self.selected_content, self.selected_border],
            (false, false) => {
                [self.disabled_container, self.disabled_content, self.disabled_border]
            }
            (false, true) => [
                self.disabled_selected_container,
                self.disabled_selected_content,
                self.disabled_selected_border,
            ],
        }
    }
}

/// An option in a [`SegmentedButton`].
#[derive(Clone)]
#[must_use]
pub struct Segment {
    label: Rc<str>,
    icon: Option<IconSource>,
    selected_icon: Option<IconSource>,
    shows_label: bool,
    selected: bool,
    toggle: Option<Toggling>,
    on_click: Option<Rc<dyn Fn()>>,
    enabled: bool,
    modifier: Modifier,
    interaction: Option<Interaction>,
}

impl Segment {
    /// Creates a segment with a label.
    pub fn new(label: impl Into<Rc<str>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            selected_icon: None,
            shows_label: true,
            selected: false,
            toggle: None,
            on_click: None,
            enabled: true,
            modifier: Modifier::new(),
            interaction: None,
        }
    }

    /// Creates a segment with an icon. Screen readers announce `label`.
    pub fn icon_only(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self { icon: icon.to_icon(), shows_label: false, ..Self::new(label) }
    }

    setters!(modifier enabled interaction on_click);

    /// Sets the icon in front of the label.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets the icon of a selected segment, which replaces the usual one. The default is a check
    /// mark.
    ///
    /// Segments created with [`Segment::icon_only`] keep their icon by default.
    pub fn selected_icon(mut self, icon: impl ToIcon) -> Self {
        self.selected_icon = icon.to_icon();
        self
    }

    /// Sets whether this is the selected segment. The default is `false`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Makes the segment switch between on and off, so that several segments can be selected.
    ///
    /// `checked` is the current state. `on_change` receives the new state when the segment is
    /// clicked. It takes precedence over [`selected`](Self::selected).
    pub fn toggle(mut self, checked: bool, on_change: impl Fn(bool) + 'static) -> Self {
        self.toggle = Some((checked, Rc::new(on_change)));
        self
    }

    fn show(self, ui: &mut Ui<'_>, look: &Look, ends: [bool; 2]) {
        let theme = ui.theme();
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let is_on = self.toggle.as_ref().map_or(self.selected, |toggle| toggle.0);
        let [container, content, border] = look.colors.pick(self.enabled, is_on);
        let [start, end] = ends.map(|is_end| if is_end { look.corners } else { Corners::NONE });
        let mut semantics = match self.toggle {
            Some(_) => Semantics::role(Role::Checkbox).toggled(is_on),
            None => Semantics::role(Role::RadioButton).selected(is_on),
        };
        if !self.shows_label {
            semantics = semantics.label(self.label.clone());
        }
        let z = Val::new(move || (is_on as u8 + 2 * interaction.is_focus_visible() as u8) as f32);
        let surface = Surface::new()
            .modifier(Modifier::new().z_index(z).then(self.modifier))
            .color(container)
            .content_color(content)
            .border(look.border_width, border)
            .shape(Corners::sides(start, end))
            .enabled(self.enabled)
            .interaction(interaction)
            .semantics(semantics)
            .click(toggling_click(self.toggle, self.on_click));
        let (modifier, color) = surface.decorate(ui);
        let modifier = modifier
            .default_min_size(MIN_WIDTH, t::CONTAINER_HEIGHT)
            .padding(look.padding)
            .wrap(Align::CENTER);

        let has_icon = self.shows_label && (is_on || self.icon.is_some());
        let shift = ui.animate((!has_icon) as u8 as f32, theme.motion.fast_spatial);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let c = c.loose();
            let room = cx.round(t::ICON_SIZE) + cx.round(ICON_SPACE);
            let label = cx.find(LABEL).expect("always there");
            let text = cx.measure(label, c.shrink(room, 0.0));
            let size = Size::new(room + text.width, text.height);
            cx.place_start(label, room * (1.0 - shift.get() / 2.0), 0.0, size.width);
            if let Some(icon) = cx.find(ICON) {
                let y = (size.height - cx.measure(icon, c).height) / 2.0;
                cx.place_start(icon, 0.0, y, size.width);
            }
            size
        };
        let style = theme.style(t::LABEL_TEXT_FONT);
        let ambient = Content { color, style, icon_size: t::ICON_SIZE };
        ui.layout(modifier, measure, |ui| {
            ui.provide(ambient, |ui| {
                let place = Modifier::new().layout_id(LABEL);
                if !self.shows_label && self.icon.is_some() {
                    let icon = self.selected_icon.filter(|_| is_on).or(self.icon);
                    return Icon::new(icon).modifier(place).show(ui);
                }
                let selected_icon = self.selected_icon.unwrap_or(icons::CHECK.into());
                match self.icon {
                    Some(icon) => changing_icon(ui, [icon, selected_icon], is_on),
                    None => growing_icon(ui, selected_icon, is_on),
                }
                Text::new(self.label).modifier(place).show(ui);
            });
        });
    }
}

fn changing_icon(ui: &mut Ui<'_>, icons: [IconSource; 2], is_on: bool) {
    let shown = ui.animate(is_on as u8 as f32, ui.theme().motion.default_effects);
    ui.stack(Modifier::new().layout_id(ICON), |ui| {
        for (icon, is_second) in icons.into_iter().zip([false, true]) {
            let alpha = Val::new(move || if is_second { shown.get() } else { 1.0 - shown.get() });
            Icon::new(icon).modifier(Modifier::new().alpha(alpha)).show(ui);
        }
    });
}

fn growing_icon(ui: &mut Ui<'_>, icon: IconSource, visible: bool) {
    let motion = ui.theme().motion;
    ui.presence(visible, motion.fast_spatial, Motion::Snap, |ui, scale| {
        let alpha = ui.anim(scale.peek());
        ui.effect((), move || alpha.animate_to(1.0, motion.default_effects));
        let origin = Point::new(if ui.is_rtl() { 1.0 } else { 0.0 }, 1.0);
        let layer =
            Val::new(move || Layer { alpha: alpha.get(), origin, ..Layer::scale(scale.get()) });
        Icon::new(icon).modifier(Modifier::new().layout_id(ICON).layer(layer)).show(ui);
    });
}

/// A row of two to five options, of which one or several can be selected.
///
/// All segments have the same width.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let view = ui.remember(|| 0);
/// let segments = ["List", "Grid", "Map"].into_iter().enumerate().map(|(i, name)| {
///     Segment::new(name).selected(view.get() == i).on_click(move || view.set(i))
/// });
/// SegmentedButton::new(segments).label("View").show(ui);
/// # }
/// ```
#[doc(alias = "SingleChoiceSegmentedButtonRow")]
#[doc(alias = "MultiChoiceSegmentedButtonRow")]
#[derive(Clone)]
#[must_use = "call `show` to add the button"]
pub struct SegmentedButton {
    segments: Vec<Segment>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    colors: Option<SegmentedButtonColors>,
    corners: Option<Corners>,
    border_width: f32,
    padding: Insets,
}

struct Look {
    colors: SegmentedButtonColors,
    corners: Corners,
    border_width: f32,
    padding: Insets,
}

impl SegmentedButton {
    /// Creates a button from its segments.
    pub fn new(segments: impl IntoIterator<Item = Segment>) -> Self {
        Self {
            segments: segments.into_iter().collect(),
            modifier: Modifier::new(),
            label: None,
            colors: None,
            corners: None,
            border_width: t::OUTLINE_WIDTH,
            padding: PADDING,
        }
    }

    setters!(modifier label);

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: SegmentedButtonColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the outer corners. By default they are fully round.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = Some(corners.into());
        self
    }

    /// Sets the width of the border in dp. The default is 1.
    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = width;
        self
    }

    /// Sets the space around the content. The default is 12 dp at the sides and 8 dp above and
    /// below.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Adds the button to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let theme = ui.theme();
            let look = Look {
                colors: self.colors.unwrap_or_else(|| SegmentedButtonColors::new(&theme.colors)),
                corners: self.corners.unwrap_or_else(|| theme.corners(t::SHAPE)),
                border_width: self.border_width,
                padding: self.padding,
            };
            let mut semantics = Semantics::default();
            if self.segments.iter().all(|segment| segment.toggle.is_none()) {
                semantics = Semantics::role(Role::RadioGroup);
            }
            semantics.label = self.label;
            let border = self.border_width;
            let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| measure(cx, c, border);
            ui.layout(self.modifier.semantics(semantics), measure, |ui| {
                let last = self.segments.len().saturating_sub(1);
                for (i, segment) in self.segments.into_iter().enumerate() {
                    segment.show(ui, &look, [i == 0, i == last]);
                }
            });
        });
    }
}

fn measure(cx: &mut MeasureCx<'_>, c: Constraints, border: f32) -> Size {
    let count = cx.len();
    let overlap = cx.round(border);
    let mut widest = 0.0f32;
    for i in 0..count {
        widest = widest.max(cx.intrinsic(i, Axis::Horizontal, Intrinsic::Max, f32::INFINITY));
    }
    let overlaps = overlap * count.saturating_sub(1) as f32;
    let width = c.constrain_width(widest * count as f32 - overlaps);
    let edge = |i: usize| (width + overlaps) * i as f32 / count as f32;

    let mut height = c.min_height;
    let mut sizes = Vec::with_capacity(count);
    for i in 0..count {
        let (start, end) = (cx.round(edge(i)), cx.round(edge(i + 1)));
        let own = Constraints::new(end - start, end - start, 0.0, c.max_height);
        height = height.max(cx.measure(i, own).height);
        sizes.push((start - overlap * i as f32, own));
    }
    for (i, (start, own)) in sizes.into_iter().enumerate() {
        if cx.size(i).height < height {
            cx.measure(i, Constraints { min_height: height, ..own });
        }
        cx.place_start(i, start, 0.0, width);
    }
    Size::new(width, height)
}
