use material3_tokens::{
    ColorKey, elevation, floating_toolbar as t, floating_toolbar_fab as fab, standard_toolbar,
    vibrant_toolbar,
};
use material3_ui::{
    Anim, Arrange, Axis, Color, Column, Constraints, Cross, Insets, Intrinsic, Measure, MeasureCx,
    Modifier, Point, Rect, Role, Row, Semantics, Shape, Size, Ui, Val,
};

use crate::bar_scroll::BarScroll;
use crate::color::ColorScheme;
use crate::fab::Fab;
use crate::scaffold::float;
use crate::setters::{Slot, setters, slots};
use crate::surface::{Elevation, Surface};
use crate::theme::Material;

/// The colors of a [`FloatingToolbar`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatingToolbarColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the text and the icons.
    pub content: Color,
    /// The color of the container of the floating action button.
    pub fab_container: Color,
    /// The color of the icon in the floating action button.
    pub fab_content: Color,
}

impl FloatingToolbarColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn standard(c: &ColorScheme) -> Self {
        Self::new(c, standard_toolbar::CONTAINER_COLOR, ColorKey::PrimaryContainer)
    }

    /// Returns the colors of toolbars with [`FloatingToolbar::vibrant`].
    pub fn vibrant(c: &ColorScheme) -> Self {
        Self::new(c, vibrant_toolbar::CONTAINER_COLOR, fab::VIBRANT_CONTAINER_COLOR)
    }

    fn new(c: &ColorScheme, container: ColorKey, fab_container: ColorKey) -> Self {
        let (container, fab_container) = (c.get(container), c.get(fab_container));
        let content = |container| c.content_for(container).unwrap_or(c.on_surface);
        Self {
            container,
            content: content(container),
            fab_container,
            fab_content: content(fab_container),
        }
    }
}

const THICKNESS: f32 = t::HORIZONTAL_CONTAINER_HEIGHT;
const FAB_SIZES: [f32; 2] = [fab::CONTAINER_WIDTH, fab::MEDIUM_CONTAINER_WIDTH];
const FAB_ELEVATION: Elevation =
    Elevation { hovered: elevation::LEVEL3, ..Elevation::flat(elevation::LEVEL2) };

/// A toolbar with actions for the current screen that floats above the content.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// FloatingToolbar::horizontal()
///     .fab(Fab::new(icons::ADD, "Add a page").on_click(|| println!("add")))
///     .show(ui, |ui| {
///         IconButton::standard(icons::UNDO, "Undo").on_click(|| println!("undo")).show(ui);
///         IconButton::standard(icons::REDO, "Redo").on_click(|| println!("redo")).show(ui);
///     });
/// # }
/// ```
#[doc(alias = "HorizontalFloatingToolbar")]
#[doc(alias = "VerticalFloatingToolbar")]
#[must_use = "call `show` to add the toolbar"]
pub struct FloatingToolbar<'a> {
    axis: Axis,
    expanded: bool,
    leading: Option<Slot<'a>>,
    trailing: Option<Slot<'a>>,
    fab: Option<Fab>,
    fab_at_start: bool,
    vibrant: bool,
    colors: Option<FloatingToolbarColors>,
    padding: Insets,
    shape: Option<Val<Shape>>,
    elevation: Option<f32>,
    collapsed_elevation: f32,
    scroll: Option<BarScroll>,
    modifier: Modifier,
}

impl<'a> FloatingToolbar<'a> {
    fn new(axis: Axis) -> Self {
        let (start, end) = (t::CONTAINER_LEADING_SPACE, t::CONTAINER_TRAILING_SPACE);
        Self {
            axis,
            expanded: true,
            leading: None,
            trailing: None,
            fab: None,
            fab_at_start: false,
            vibrant: false,
            colors: None,
            padding: Insets::new(start, start, end, end),
            shape: None,
            elevation: None,
            collapsed_elevation: elevation::LEVEL0,
            scroll: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a toolbar whose actions are next to each other.
    pub fn horizontal() -> Self {
        Self::new(Axis::Horizontal)
    }

    /// Creates a toolbar whose actions are above each other.
    pub fn vertical() -> Self {
        Self::new(Axis::Vertical)
    }

    setters!(modifier);
    slots! {
        /// Sets the content before the actions, which is only visible while the toolbar is
        /// expanded.
        ///
        /// It does not appear in a toolbar with a [`fab`](Self::fab).
        #[doc(alias = "leadingContent")]
        leading
        /// Sets the content after the actions, which is only visible while the toolbar is expanded.
        ///
        /// It does not appear in a toolbar with a [`fab`](Self::fab).
        #[doc(alias = "trailingContent")]
        trailing
    }

    /// Sets whether the toolbar shows everything. The default is `true`.
    ///
    /// A collapsed toolbar shows only its [`fab`](Self::fab). Without one, it hides the leading and
    /// the trailing content.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets the floating action button next to the toolbar.
    ///
    /// The toolbar determines its colors, its elevation and its size, which grows when the toolbar
    /// collapses.
    #[doc(alias = "floatingActionButton")]
    pub fn fab(mut self, fab: Fab) -> Self {
        self.fab = Some(fab);
        self
    }

    /// Places the floating action button before the toolbar instead of behind it.
    #[doc(alias = "floatingActionButtonPosition")]
    pub fn fab_at_start(mut self) -> Self {
        self.fab_at_start = true;
        self
    }

    /// Uses more noticeable colors. [`colors`](Self::colors) takes precedence.
    pub fn vibrant(mut self) -> Self {
        self.vibrant = true;
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: FloatingToolbarColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the space around the content. The default is 8 dp on all sides.
    #[doc(alias = "contentPadding")]
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the height of the shadow while the toolbar is expanded, in dp.
    ///
    /// The default is 0, and 1 next to a floating action button.
    #[doc(alias = "expandedShadowElevation")]
    pub fn elevation(mut self, elevation: f32) -> Self {
        self.elevation = Some(elevation);
        self
    }

    /// Sets the height of the shadow while the toolbar is collapsed, in dp. The default is 0.
    #[doc(alias = "collapsedShadowElevation")]
    pub fn collapsed_elevation(mut self, elevation: f32) -> Self {
        self.collapsed_elevation = elevation;
        self
    }

    /// Moves the toolbar out of the window while the content scrolls, as `scroll` determines.
    #[doc(alias = "scrollBehavior")]
    #[doc(alias = "FloatingToolbarExitDirection")]
    pub fn scroll(mut self, scroll: BarScroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Adds the toolbar to the interface. `content` adds the actions.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let (axis, expanded) = (self.axis, self.expanded);
        let colors = self.colors.unwrap_or_else(|| {
            let new = if self.vibrant {
                FloatingToolbarColors::vibrant
            } else {
                FloatingToolbarColors::standard
            };
            new(&theme.colors)
        });
        let motion = theme.motion.fast_spatial;
        let progress = ui.animate(expanded as u8 as f32, motion);

        let collapses = self.fab.is_some() || self.leading.is_some() || self.trailing.is_some();
        let mut semantics = Semantics::role(Role::Toolbar);
        semantics.expanded = collapses.then_some(expanded);
        let outer = self.modifier.semantics(semantics);
        let (outer, bar) = leaves(ui, self.scroll, axis, outer);

        let rest = if self.fab.is_some() { elevation::LEVEL1 } else { elevation::LEVEL0 };
        let elevations = [self.collapsed_elevation, self.elevation.unwrap_or(rest)];
        let bar = Surface::new()
            .modifier(bar)
            .color(colors.container)
            .content_color(colors.content)
            .shape(self.shape.unwrap_or_else(|| theme.corners(t::CONTAINER_SHAPE).into()))
            .elevation(Val::new(move || mix(elevations, progress.get().min(1.0))));

        if let Some(button) = self.fab {
            let first = self.fab_at_start;
            let scroll = ui.scroll_state();
            let layout = NextToFab { axis, first, expanded: progress };
            return ui.layout(outer, layout, |ui| {
                let button = button
                    .color(colors.fab_container)
                    .content_color(colors.fab_content)
                    .elevation(FAB_ELEVATION)
                    .modifier(Modifier::new().layout_id(FAB).z_index(1.0));
                let bar = bar.modifier(Modifier::new().layout_id(BAR).inert(!expanded));
                let toolbar = |ui: &mut Ui<'_>| {
                    let (modifier, color) = bar.decorate(ui);
                    let modifier = modifier.padding(self.padding);
                    let modifier = match axis {
                        Axis::Horizontal => modifier.horizontal_scroll(scroll),
                        Axis::Vertical => modifier.vertical_scroll(scroll),
                    };
                    ui.with_color(color, |ui| line(ui, axis, modifier, content));
                };
                if first {
                    button.show(ui);
                    toolbar(ui);
                } else {
                    toolbar(ui);
                    button.show(ui);
                }
            });
        }

        let (modifier, color) = bar.modifier(outer).decorate(ui);
        let thickness = match axis {
            Axis::Horizontal => Modifier::new().height_in(THICKNESS, f32::INFINITY),
            Axis::Vertical => Modifier::new().width_in(THICKNESS, f32::INFINITY),
        };
        let modifier = modifier.then(thickness).padding(self.padding);
        let alone = !expanded || (self.leading.is_none() && self.trailing.is_none());
        let balance = ui.animate(alone as u8 as f32, theme.motion.default_effects);
        let extra = |ui: &mut Ui<'_>, actions: Option<Slot<'_>>, is_leading: bool| {
            let Some(actions) = actions else { return };
            let anchor = match axis {
                Axis::Horizontal => is_leading != expanded,
                Axis::Vertical => is_leading,
            };
            let show = |ui: &mut Ui<'_>, visible| {
                let modifier = Modifier::new().clip(Shape::RECT).inert(!expanded);
                let layout = Reveal { axis, visible, anchor: anchor as u8 as f32 };
                ui.layout(modifier, layout, |ui| line(ui, axis, Modifier::new(), actions));
            };
            ui.key(is_leading, |ui| ui.presence(expanded, motion, motion, show));
        };
        ui.with_color(color, |ui| {
            line(ui, axis, modifier, |ui| {
                extra(ui, self.leading, true);
                ui.layout(Modifier::new(), Balanced { axis, amount: balance }, |ui| {
                    line(ui, axis, Modifier::new(), content);
                });
                extra(ui, self.trailing, false);
            });
        });
    }
}

fn mix([from, to]: [f32; 2], t: f32) -> f32 {
    from + (to - from) * t
}

fn line(ui: &mut Ui<'_>, axis: Axis, modifier: Modifier, content: impl FnOnce(&mut Ui<'_>)) {
    let (arrange, align) = (Arrange::CENTER, Cross::CENTER);
    match axis {
        Axis::Horizontal => Row::new().modifier(modifier).arrange(arrange).show(ui, content),
        Axis::Vertical => {
            Column::new().modifier(modifier).arrange(arrange).align(align).show(ui, content);
        }
    }
}

fn leaves(
    ui: &mut Ui<'_>,
    scroll: Option<BarScroll>,
    axis: Axis,
    modifier: Modifier,
) -> (Modifier, Modifier) {
    float(ui, scroll);
    let Some(scroll) = scroll.filter(|scroll| !scroll.is_pinned()) else {
        return (modifier, Modifier::new());
    };
    let way = ui.remember(|| 0.0);
    let out = if axis == Axis::Horizontal { Axis::Vertical } else { Axis::Horizontal };
    let (window, rtl) = (ui.window_size(), ui.is_rtl());
    let placed = move |place: Rect| {
        let (from, to) = (out.of(place.origin()), out.of(Point::new(place.x1, place.y1)));
        let end = out.main(window);
        way.set(if from + to < end { -to } else { end - from });
        scroll.set_range(way.peek().abs());
    };
    let offset = move || {
        let by = scroll.collapsed() * way.get();
        out.point(if rtl && out == Axis::Horizontal { -by } else { by }, 0.0)
    };
    let all = modifier.on_placed(placed).offset(Val::new(offset)).inert(scroll.is_gone());
    (all, Modifier::new().draggable(scroll.drag(out, Val::new(move || way.get().signum()))))
}

const BAR: u32 = 0;
const FAB: u32 = 1;

struct NextToFab {
    axis: Axis,
    first: bool,
    expanded: Anim<f32>,
}

impl Measure for NextToFab {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (axis, expanded) = (self.axis, self.expanded.get());
        let (_, space, cross_min, cross_max) = c.along(axis);
        let [small, large] = FAB_SIZES;
        let cross = cx.round(large).max(cross_min).min(cross_max);
        let next_to_it = cx.round(small) + cx.round(fab::BETWEEN_SPACE);

        let side = cx.round(mix([large, small], expanded));
        let mut length = next_to_it;
        if let Some(bar) = cx.find(BAR) {
            let whole = cx.intrinsic(bar, axis, Intrinsic::Max, THICKNESS);
            let whole = whole.min((space - next_to_it).max(0.0));
            let shown = cx.round(whole * expanded.clamp(0.0, 1.0));
            let thickness = (THICKNESS.min(cross_max), cross_max);
            let size = cx.measure(bar, Constraints::from_axis(axis, (0.0, shown), thickness));
            length += whole;
            let at = if self.first { next_to_it } else { whole - axis.main(size) };
            self.place(cx, bar, at, length, cross);
        }
        if let Some(button) = cx.find(FAB) {
            cx.measure(button, Constraints::fixed(Size::square(side)));
            self.place(cx, button, if self.first { 0.0 } else { length - side }, length, cross);
        }
        axis.size(length, cross)
    }
}

impl NextToFab {
    fn place(&self, cx: &mut MeasureCx<'_>, child: usize, at: f32, length: f32, cross: f32) {
        let middle = (cross - self.axis.cross(cx.size(child))) / 2.0;
        let at = self.axis.point(at, middle);
        cx.place_start(child, at.x, at.y, self.axis.size(length, cross).width);
    }
}

struct Reveal {
    axis: Axis,
    visible: Anim<f32>,
    anchor: f32,
}

impl Measure for Reveal {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let content = cx.measure(0, c.loose());
        let whole = self.axis.main(content);
        let shown = cx.round(whole * self.visible.get().max(0.0));
        let size = self.axis.size(shown, self.axis.cross(content));
        let at = self.axis.point((shown - whole) * self.anchor, 0.0);
        cx.place_start(0, at.x, at.y, size.width);
        size
    }
}

struct Balanced {
    axis: Axis,
    amount: Anim<f32>,
}

impl Measure for Balanced {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let content = cx.measure(0, c);
        let margin = cx.touch_margin(0).unwrap_or(Point::ZERO);
        let missing = match self.axis {
            Axis::Horizontal => margin.y - margin.x,
            Axis::Vertical => margin.x - margin.y,
        };
        let space = missing.max(0.0) * self.amount.get();
        let at = self.axis.point(space, 0.0);
        cx.place(0, at.x, at.y);
        let length = cx.round(self.axis.main(content) + 2.0 * space);
        self.axis.size(length, self.axis.cross(content))
    }
}
