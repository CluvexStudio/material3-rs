use std::cell::Cell;
use std::rc::Rc;

use material3_tokens::{
    divider, primary_navigation_tab as primary, secondary_navigation_tab as secondary, state_layer,
};
use material3_ui::{
    Arrange, Axis, Brush, Canvas, Click, Color, Column, Constraints, Cross, Interaction, Intrinsic,
    LazyState, Measure, MeasureCx, Modifier, Radii, Rect, Role, Row, ScrollState, Semantics, Shape,
    Size, State, TextAlign, Ui, Val,
};

use crate::badge::Badge;
use crate::color::ColorScheme;
use crate::icon::{IconSource, ToIcon};
use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;

const PADDING: f32 = 16.0;
const ICON_SPACE: f32 = 8.0;
const TALL_HEIGHT: f32 = 72.0;
const ICON_TO_BASELINE: f32 = 20.0;
const BASELINE_TO_INDICATOR: [f32; 2] = [14.0, 6.0];
const LABEL_PADDING: f32 = 10.0;

const EDGE_PADDING: f32 = 52.0;
const MIN_TAB_WIDTH: f32 = 90.0;

const INDICATOR_HEIGHT: f32 = primary::ACTIVE_INDICATOR_HEIGHT;
const MIN_INDICATOR_WIDTH: f32 = 24.0;

/// The colors of [`Tabs`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabsColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the text and the icon of the selected tab.
    pub active: Color,
    /// The color of the text and the icons of the other tabs.
    pub inactive: Color,
    /// The color of the line below the selected tab.
    pub indicator: Color,
    /// The color of the line below all tabs.
    pub divider: Color,
}

impl TabsColors {
    /// Returns the colors of [`Tabs::primary`] in the color scheme `c`.
    pub fn primary(c: &ColorScheme) -> Self {
        let active = c.get(primary::ACTIVE_LABEL_TEXT_COLOR);
        Self {
            container: c.get(primary::CONTAINER_COLOR),
            active,
            inactive: active,
            indicator: c.get(primary::ACTIVE_INDICATOR_COLOR),
            divider: c.get(divider::COLOR),
        }
    }

    /// Returns the colors of [`Tabs::secondary`] in the color scheme `c`.
    pub fn secondary(c: &ColorScheme) -> Self {
        let active = c.get(secondary::ACTIVE_LABEL_TEXT_COLOR);
        Self {
            container: c.get(secondary::CONTAINER_COLOR),
            active,
            inactive: active,
            ..Self::primary(c)
        }
    }
}

type DrawIndicator = Rc<dyn Fn(&mut Canvas<'_>, Rect)>;

/// A row of tabs that switch between related contents.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let chosen = ui.remember(|| 0);
/// Tabs::primary(chosen.get()).on_change(move |index| chosen.set(index)).show(ui, |ui| {
///     Tab::new("Photos").icon(icons::IMAGE).show(ui);
///     Tab::new("Albums").icon(icons::FOLDER).show(ui);
/// });
/// # }
/// ```
///
/// Tabs above pages that can be swiped:
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let pages = ui.lazy_state();
/// Tabs::secondary(pages.page()).pager(pages).show(ui, |ui| {
///     Tab::new("Overview").show(ui);
///     Tab::new("Reviews").show(ui);
/// });
/// LazyList::row(2).state(pages).paged().show(ui, |ui, page| ui.text(format!("Page {page}")));
/// # }
/// ```
#[doc(alias = "TabRow")]
#[doc(alias = "PrimaryTabRow")]
#[doc(alias = "SecondaryTabRow")]
#[doc(alias = "PrimaryScrollableTabRow")]
#[doc(alias = "SecondaryScrollableTabRow")]
#[must_use = "call `show` to add the tabs"]
#[doc(alias = "ScrollableTabRow")]
pub struct Tabs {
    selected: usize,
    is_primary: bool,
    scrollable: bool,
    scroll: Option<ScrollState>,
    edge_padding: f32,
    min_tab_width: f32,
    position: Option<Val<f32>>,
    on_change: Option<Rc<dyn Fn(usize)>>,
    colors: Option<TabsColors>,
    indicator: Option<DrawIndicator>,
    modifier: Modifier,
}

impl Tabs {
    fn new(selected: usize, is_primary: bool) -> Self {
        Self {
            selected,
            is_primary,
            scrollable: false,
            scroll: None,
            edge_padding: EDGE_PADDING,
            min_tab_width: MIN_TAB_WIDTH,
            position: None,
            on_change: None,
            colors: None,
            indicator: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates tabs for the main contents of a screen. `selected` is the index of the selected tab.
    ///
    /// The line below the selected tab is as wide as its content.
    pub fn primary(selected: usize) -> Self {
        Self::new(selected, true)
    }

    /// Creates tabs for the parts of one content. `selected` is the index of the selected tab.
    ///
    /// The line below the selected tab is as wide as the tab.
    pub fn secondary(selected: usize) -> Self {
        Self::new(selected, false)
    }

    setters!(modifier);

    /// Calls `f` with the index of a tab when it is clicked.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Gives the tabs the width of their content and lets the row scroll.
    ///
    /// By default all tabs share the width equally.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Makes the row scroll with `state`, to read and change its position from outside.
    #[doc(alias = "scrollState")]
    pub fn scroll(mut self, state: ScrollState) -> Self {
        self.scroll = Some(state);
        self.scrollable()
    }

    /// Sets the space before the first and after the last tab of a scrollable row in dp. The
    /// default is 52 dp.
    pub fn edge_padding(mut self, padding: f32) -> Self {
        self.edge_padding = padding;
        self
    }

    /// Sets the smallest width of a tab in a scrollable row in dp. The default is 90 dp.
    pub fn min_tab_width(mut self, width: f32) -> Self {
        self.min_tab_width = width;
        self
    }

    /// Sets the position of the line, where 1.5 is in the middle between the tabs 1 and 2.
    ///
    /// By default the line moves to the selected tab with an animation.
    pub fn position(mut self, position: impl Into<Val<f32>>) -> Self {
        self.position = Some(position.into());
        self
    }

    /// Connects the tabs with the pages of a [`LazyList`](material3_ui::LazyList).
    ///
    /// The line follows the pages, and a click on a tab scrolls to its page. This sets
    /// [`position`](Self::position) and [`on_change`](Self::on_change).
    pub fn pager(self, pages: LazyState) -> Self {
        self.position(Val::new(move || pages.page_position()))
            .on_change(move |index| pages.animate_to(index))
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: TabsColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Draws your own indicator instead of the line.
    ///
    /// `draw` receives the area of the selected tab, which is as high as the row.
    pub fn indicator(mut self, draw: impl Fn(&mut Canvas<'_>, Rect) + 'static) -> Self {
        self.indicator = Some(Rc::new(draw));
        self
    }

    /// Adds the tabs to the interface. `tabs` adds every [`Tab`].
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, tabs: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, tabs));
    }

    fn build(self, ui: &mut Ui<'_>, tabs: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let colors = self.colors.unwrap_or_else(|| {
            let new = if self.is_primary { TabsColors::primary } else { TabsColors::secondary };
            new(&theme.colors)
        });
        let areas = ui.remember(Vec::new);
        let scroll = self.scrollable.then(|| self.scroll.unwrap_or_else(|| ui.scroll_state()));
        let indicator = ui.anim(Rect::ZERO);

        let is_driven = self.position.is_some();
        let position = self.position.unwrap_or(Val::Const(self.selected as f32));
        let (motion, rtl) = (theme.motion.default_spatial, ui.is_rtl());
        let followed = ui.remember(|| None);
        ui.watch(move || {
            let position = position.get();
            let Some(area) = areas.with(|areas| between(areas, position)) else { return };
            let before = followed.peek();
            followed.set(Some(position));
            let (is_first, is_new) = (before.is_none(), before != Some(position));
            if is_driven || is_first || !(is_new || indicator.is_running()) {
                indicator.snap_to(area);
            } else {
                indicator.animate_to(area, motion);
            }
            if let Some(scroll) = scroll
                && (is_new || scroll.is_scrolling())
            {
                let (middle, viewport) = (area.center().x, scroll.viewport());
                let middle = if rtl { scroll.max() + viewport - middle } else { middle };
                let offset = middle - viewport / 2.0;
                if is_first {
                    scroll.scroll_to(offset);
                } else {
                    scroll.animate_to(offset, motion);
                }
            }
        });

        let draw_divider = move |c: &mut Canvas<'_>| {
            let (size, thickness) = (c.size(), c.round(divider::THICKNESS));
            let line = Rect::new(0.0, size.height - thickness, size.width, size.height);
            c.fill_rect(line, &Brush::Solid(colors.divider));
        };
        let radii = Radii(if self.is_primary { primary::ACTIVE_INDICATOR_SHAPE } else { [0.0; 4] });
        let custom = self.indicator;
        let draw_indicator = move |c: &mut Canvas<'_>| {
            let area = indicator.get();
            if area.is_empty() {
                return;
            }
            if let Some(draw) = &custom {
                return draw(c, area);
            }
            let bar = Rect { y0: area.y1 - c.round(INDICATOR_HEIGHT), ..area };
            c.fill_rrect(bar, radii, &Brush::Solid(colors.indicator));
        };

        let (modifier, _) = Surface::new()
            .modifier(self.modifier)
            .color(colors.container)
            .content_color(colors.active)
            .semantics(Semantics::role(Role::TabList))
            .decorate(ui);
        let modifier = modifier.focus_group().fill_width();
        let modifier = match scroll {
            None => modifier.draw_front(draw_indicator).draw_front(draw_divider),
            Some(scroll) => modifier
                .draw_behind(draw_divider)
                .horizontal_scroll(scroll)
                .draw_front(draw_indicator),
        };

        let run = ui.remember(|| 0);
        run.set(run.peek() + 1);
        let group = Group {
            run: run.peek(),
            count: Cell::new(0),
            selected: self.selected,
            colors,
            on_change: self.on_change,
        };
        let layout = RowLayout {
            scrolls: self.scrollable.then_some([self.edge_padding, self.min_tab_width]),
            fits_content: self.is_primary,
            areas,
        };
        ui.layout(modifier, layout, |ui| ui.provide(group, tabs));
    }
}

fn between(areas: &[Rect], position: f32) -> Option<Rect> {
    let last = areas.len().checked_sub(1)?;
    let position = position.clamp(0.0, last as f32);
    let (from, to) = (areas[position as usize], areas[position.ceil() as usize]);
    let mix = |from: f32, to: f32| from + (to - from) * position.fract();
    Some(Rect { x0: mix(from.x0, to.x0), x1: mix(from.x1, to.x1), ..from })
}

struct Group {
    run: u32,
    count: Cell<usize>,
    selected: usize,
    colors: TabsColors,
    on_change: Option<Rc<dyn Fn(usize)>>,
}

impl PartialEq for Group {
    fn eq(&self, other: &Self) -> bool {
        self.run == other.run
    }
}

struct RowLayout {
    scrolls: Option<[f32; 2]>,
    fits_content: bool,
    areas: State<Vec<Rect>>,
}

impl Measure for RowLayout {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let count = cx.len();
        let wanted = |cx: &mut MeasureCx<'_>, i: usize, axis: Axis, cross: f32| {
            cx.intrinsic(i, axis, Intrinsic::Max, cross)
        };
        let widest = |cx: &mut MeasureCx<'_>| {
            (0..count).map(|i| wanted(cx, i, Axis::Horizontal, f32::INFINITY)).fold(0.0, f32::max)
        };
        let whole = match self.scrolls {
            None if c.max_width.is_finite() => c.max_width,
            None => widest(cx) * count as f32,
            Some(_) => f32::INFINITY,
        };
        let share = whole / count as f32;
        let height = (0..count).map(|i| wanted(cx, i, Axis::Vertical, share)).fold(0.0, f32::max);
        let height = c.constrain_height(height);

        let [edge, min_width] = self.scrolls.unwrap_or_default();
        let mut starts = Vec::with_capacity(count + 1);
        starts.push(cx.round(edge));
        for i in 0..count {
            let tab = match self.scrolls {
                Some(_) => Constraints::new(min_width, f32::INFINITY, height, height),
                None => {
                    let width = cx.round(share * (i + 1) as f32) - starts[i];
                    Constraints::fixed(Size::new(width, height))
                }
            };
            starts.push(starts[i] + cx.measure(i, tab).width);
        }
        let width = if self.scrolls.is_some() { starts[count] + cx.round(edge) } else { whole };

        let mut areas = Vec::with_capacity(count);
        for i in 0..count {
            let (start, end) = (starts[i], starts[i + 1]);
            cx.place_start(i, start, 0.0, width);
            let mut area = Rect::new(start, 0.0, end, height);
            if self.fits_content {
                let content = wanted(cx, i, Axis::Horizontal, height).min(end - start);
                let content = (content - 2.0 * PADDING).max(MIN_INDICATOR_WIDTH);
                area = Rect::from_center_size(area.center(), Size::new(content, height));
            }
            if cx.is_rtl() {
                (area.x0, area.x1) = (width - area.x1, width - area.x0);
            }
            areas.push(area);
        }
        if !cx.is_intrinsic() {
            self.areas.set(areas);
        }
        Size::new(width, height)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum IconPlace {
    Above,
    Beside,
    Alone,
}

/// A tab in [`Tabs`].
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Tabs::primary(0).show(ui, |ui| {
///     Tab::new("Chats").icon(icons::CHAT).badge("3").show(ui);
///     Tab::new("Calls").icon(icons::CALL).show(ui);
/// });
/// # }
/// ```
#[doc(alias = "LeadingIconTab")]
#[derive(Clone)]
#[must_use = "call `show` to add the tab"]
pub struct Tab {
    label: Rc<str>,
    icon: Option<(IconSource, IconPlace)>,
    badge: Option<Badge>,
    enabled: bool,
    interaction: Option<Interaction>,
    modifier: Modifier,
}

impl Tab {
    /// Creates a tab with a label.
    pub fn new(label: impl Into<Rc<str>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            enabled: true,
            interaction: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a tab with an icon. The label is only the name for screen readers.
    pub fn icon_only(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self::new(label).with_icon(icon, IconPlace::Alone)
    }

    setters!(modifier enabled interaction);

    fn with_icon(mut self, icon: impl ToIcon, place: IconPlace) -> Self {
        self.icon = icon.to_icon().map(|icon| (icon, place));
        self
    }

    /// Sets the icon above the label.
    pub fn icon(self, icon: impl ToIcon) -> Self {
        self.with_icon(icon, IconPlace::Above)
    }

    /// Sets the icon in front of the label. It replaces [`icon`](Self::icon).
    pub fn leading_icon(self, icon: impl ToIcon) -> Self {
        self.with_icon(icon, IconPlace::Beside)
    }

    /// Sets a badge on the icon above the label, or on the label.
    pub fn badge(mut self, badge: impl Into<Badge>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Adds the tab to the interface.
    ///
    /// # Panics
    ///
    /// Panics outside of the content of [`Tabs`].
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let (modifier, color) = self.decorate(ui);
            let style = ui.theme().style(primary::LABEL_TEXT_FONT);
            ui.with_content(color, style, |ui| self.content(ui, modifier));
        });
    }

    /// Adds the tab with your own content instead of the icon and the label.
    ///
    /// The label is then only the name for screen readers.
    ///
    /// # Panics
    ///
    /// Panics outside of the content of [`Tabs`].
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let (modifier, color) = self.decorate(ui);
            let column = Column::new().modifier(modifier).align(Cross::CENTER);
            ui.with_color(color, |ui| column.arrange(Arrange::CENTER).show(ui, content));
        });
    }

    fn decorate(&self, ui: &mut Ui<'_>) -> (Modifier, Val<Color>) {
        let group = ui.local::<Group>().expect("tabs belong into the content of `Tabs`");
        let index = ui.remember_with(group.run, |_| group.count.replace(group.count.get() + 1));
        let index = index.peek();
        let (selected, colors) = (index == group.selected, group.colors);
        let theme = ui.theme();
        let (color, motion) = if selected {
            (colors.active, theme.motion.default_effects)
        } else {
            (colors.inactive, theme.motion.fast_effects)
        };
        let color = if self.enabled { color } else { color.fade(state_layer::DISABLED_OPACITY) };
        let color = ui.animate(color, motion).into();

        let mut semantics = Semantics::role(Role::Tab).selected(selected).label(self.label.clone());
        semantics.value = self.badge.as_ref().and_then(Badge::words);
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let on_change = group.on_change.clone();
        let click = Click::new(interaction, move || {
            if let Some(f) = &on_change {
                f(index);
            }
        });
        let modifier = self.modifier.clone();
        let modifier = focus_ring(modifier, ui, &theme, interaction, &Shape::RECT.into())
            .semantics(semantics)
            .click(click.enabled(self.enabled));
        let active = colors.active.into();
        (feedback(modifier, &theme, interaction, active, Area::Bounds), color)
    }

    fn content(self, ui: &mut Ui<'_>, modifier: Modifier) {
        let Self { label, icon, badge, .. } = self;
        let text = Text::new(label).align(TextAlign::Center).max_lines(2);
        if let Some((icon, IconPlace::Above)) = icon {
            return ui.layout(modifier, icon_above_label, |ui| {
                marked(ui, badge, |ui| ui.icon(icon));
                text.show(ui);
            });
        }
        let modifier = modifier.default_min_size(0.0, primary::CONTAINER_HEIGHT);
        let is_beside = matches!(icon, Some((_, IconPlace::Beside)));
        let modifier = modifier.padding_xy(PADDING, if is_beside { 0.0 } else { LABEL_PADDING });
        Row::new().modifier(modifier).arrange(Arrange::Spaced(ICON_SPACE, 0.0)).show(ui, |ui| {
            if let Some((icon, IconPlace::Alone)) = icon {
                return marked(ui, badge, |ui| ui.icon(icon));
            }
            if let Some((icon, _)) = icon {
                ui.icon(icon);
            }
            marked(ui, badge, |ui| text.show(ui));
        });
    }
}

fn marked(ui: &mut Ui<'_>, badge: Option<Badge>, content: impl FnOnce(&mut Ui<'_>)) {
    match badge {
        Some(badge) => badge.show_on(ui, content),
        None => content(ui),
    }
}

fn icon_above_label(cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
    let icon = cx.measure(0, c.loose());
    let label = cx.measure(1, c.loose().shrink(2.0 * PADDING, 0.0));
    let height = (icon.height + label.height + ICON_TO_BASELINE).max(TALL_HEIGHT);
    let size = c.constrain(Size::new(icon.width.max(label.width + 2.0 * PADDING), height));

    let first = cx.baseline(1).unwrap_or(label.height);
    let last = cx.last_baseline(1).unwrap_or(label.height);
    let below = BASELINE_TO_INDICATOR[(first != last) as usize] + INDICATOR_HEIGHT;
    let y = (size.height + height) / 2.0 - below - last;
    cx.place(1, (size.width - label.width) / 2.0, y);
    let icon_y = y + first - ICON_TO_BASELINE - icon.height;
    cx.place(0, (size.width - icon.width) / 2.0, icon_y);
    size
}
