use material3_tokens::navigation_bar as bar;
use material3_ui::{
    Axis, Color, Constraints, Insets, Intrinsic, MeasureCx, Modifier, Role, Semantics, Size, Ui,
    Val,
};

use crate::navigation_item::{IconPosition, Kind, NavigationLabels, Place};
use crate::scaffold::dock;
use crate::setters::setters;
use crate::surface::Surface;
use crate::theme::Material;

const TALL_ITEM_SPACE: f32 = 8.0;

/// A bar at the bottom of a screen that switches between three to five destinations.
///
/// It suits narrow windows. A [`NavigationRail`](crate::NavigationRail) suits wider ones, and
/// [`NavigationSuite`](crate::NavigationSuite) chooses between them.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let page = ui.remember(|| "Home");
/// NavigationBar::new().show(ui, |ui| {
///     for (icon, name) in [(icons::HOME, "Home"), (icons::SEARCH, "Search")] {
///         ui.key(name, |ui| {
///             NavigationItem::new(icon, name)
///                 .selected(page.get() == name)
///                 .on_click(move || page.set(name))
///                 .show(ui);
///         });
///     }
/// });
/// # }
/// ```
#[doc(alias = "ShortNavigationBar")]
#[must_use = "call `show` to add the bar"]
pub struct NavigationBar {
    tall: bool,
    centered: bool,
    icon_position: IconPosition,
    labels: NavigationLabels,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    modifier: Modifier,
}

impl Default for NavigationBar {
    fn default() -> Self {
        Self::new()
    }
}

impl NavigationBar {
    /// Creates a bar that is 64 dp high.
    pub fn new() -> Self {
        Self {
            tall: false,
            centered: false,
            icon_position: IconPosition::Top,
            labels: NavigationLabels::Always,
            color: None,
            content_color: None,
            modifier: Modifier::new(),
        }
    }

    /// Makes the bar 80 dp high, as in earlier versions of Material 3.
    ///
    /// The icons are then always above the labels.
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    /// Moves the items closer to the middle instead of sharing the whole width.
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    /// Sets the place of the icons. The default is [`IconPosition::Top`].
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Sets which items show their label. The default is [`NavigationLabels::Always`].
    pub fn labels(mut self, labels: NavigationLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Sets the color of the container. By default it follows from the theme.
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of the text and the icons. By default it follows from the color of the
    /// container.
    ///
    /// A [`NavigationItem`](crate::NavigationItem) has colors of its own.
    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    setters!(modifier);

    /// Adds the bar to the interface. `items` adds every [`NavigationItem`](crate::NavigationItem).
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, items: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, items));
    }

    fn build(self, ui: &mut Ui<'_>, items: impl FnOnce(&mut Ui<'_>)) {
        let height = if self.tall { bar::TALL_CONTAINER_HEIGHT } else { bar::CONTAINER_HEIGHT };
        let insets = Insets { top: 0.0, ..ui.safe_area() };
        dock(ui, None, insets.bottom + height);

        let color = ui.theme().color(bar::CONTAINER_COLOR);
        let mut surface = Surface::new()
            .modifier(self.modifier)
            .color(self.color.unwrap_or_else(|| color.into()))
            .semantics(Semantics::role(Role::TabList));
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);
        let modifier = modifier.fill_width().padding(insets).default_min_size(0.0, height);

        let (space, centered) = (if self.tall { TALL_ITEM_SPACE } else { 0.0 }, self.centered);
        let kind = if self.tall { Kind::TallBar } else { Kind::Bar(self.icon_position) };
        let place = Place { kind, labels: self.labels };
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| arrange(cx, c, space, centered);
        ui.layout(modifier, measure, |ui| {
            ui.with_color(color, |ui| ui.provide(place, items));
        });
    }
}

fn arrange(cx: &mut MeasureCx<'_>, c: Constraints, space: f32, centered: bool) -> Size {
    let count = cx.len();
    if count == 0 {
        return Size::new(if c.max_width.is_finite() { c.max_width } else { 0.0 }, c.min_height);
    }
    let spaces = space * (count - 1) as f32;
    let width = if c.max_width.is_finite() {
        c.max_width
    } else {
        let wanted = |i| cx.intrinsic(i, Axis::Horizontal, Intrinsic::Max, f32::INFINITY);
        spaces + (0..count).map(wanted).fold(0.0, f32::max) * count as f32
    };
    let mut margin = if centered { width * side_margin(count) } else { 0.0 };
    let largest = (width - spaces) / count as f32;
    let usual = largest - 2.0 * margin / count as f32;
    let height = (0..count)
        .map(|i| cx.intrinsic(i, Axis::Vertical, Intrinsic::Max, usual))
        .fold(c.min_height, f32::max)
        .min(c.max_height);

    let widths: Vec<f32> = (0..count)
        .map(|i| {
            if !centered {
                return usual;
            }
            let wanted = cx.intrinsic(i, Axis::Horizontal, Intrinsic::Max, height);
            let own = cx.ceil(wanted.min(largest).max(usual));
            margin -= (own - usual) / 2.0;
            own
        })
        .collect();
    let mut x = cx.round(margin);
    for (i, own) in widths.into_iter().enumerate() {
        let (start, end) = (cx.round(x), cx.round(x + own));
        cx.measure(i, Constraints::fixed(Size::new(end - start, height)));
        cx.place_start(i, start, 0.0, width);
        x += own + space;
    }
    Size::new(width, height)
}

fn side_margin(count: usize) -> f32 {
    if count > 6 { 0.0 } else { (100.0 - 10.0 * (count as f32 + 3.0)) / 200.0 }
}
