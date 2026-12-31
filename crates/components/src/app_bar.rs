use std::rc::Rc;

use material3_tokens::{
    TypeKey, app_bar, app_bar_large, app_bar_large_flexible, app_bar_medium,
    app_bar_medium_flexible, app_bar_small, bottom_app_bar, docked_toolbar,
};
use material3_ui::{
    Align, Arrange, Axis, Color, Column, Constraints, Cross, Easing, Insets, Measure, MeasureCx,
    Modifier, Role, Row, Semantics, Shape, Size, Stack, TextAlign, Ui, Val, untracked,
};

use crate::bar_scroll::BarScroll;
use crate::color::ColorScheme;
use crate::scaffold::dock;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;

/// The colors of a [`TopAppBar`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopAppBarColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the container while content is behind it or the bar is collapsed.
    pub scrolled_container: Color,
    /// The color of the navigation icon.
    pub navigation_icon: Color,
    /// The color of the title.
    pub title: Color,
    /// The color of the subtitle.
    pub subtitle: Color,
    /// The color of the actions.
    pub actions: Color,
}

impl TopAppBarColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        Self {
            container: c.get(app_bar::CONTAINER_COLOR),
            scrolled_container: c.get(app_bar::ON_SCROLL_CONTAINER_COLOR),
            navigation_icon: c.get(app_bar::LEADING_ICON_COLOR),
            title: c.get(app_bar::TITLE_COLOR),
            subtitle: c.get(app_bar::SUBTITLE_COLOR),
            actions: c.get(app_bar::TRAILING_ICON_COLOR),
        }
    }
}

const PADDING: f32 = 4.0;
const TITLE_INSET: f32 = 16.0 - PADDING;
const MEDIUM_BASELINE: f32 = 24.0;
const LARGE_BASELINE: f32 = 28.0;

struct LowerRow {
    height: [f32; 2],
    fonts: [TypeKey; 2],
    baseline: f32,
    lines: usize,
}

/// A bar at the top of a screen with its title, a navigation icon and actions.
///
/// Usually it is the [`Scaffold::top_bar`](crate::Scaffold::top_bar) of a screen. The bar keeps
/// clear of the safe area.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// TopAppBar::small("Inbox")
///     .navigation_icon(|ui| IconButton::standard(icons::MENU, "Menu").show(ui))
///     .actions(|ui| IconButton::standard(icons::SEARCH, "Search").show(ui))
///     .show(ui);
/// # }
/// ```
///
/// A large bar that becomes small when the content scrolls:
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let scroll = BarScroll::exit_until_collapsed(ui);
/// Scaffold::new()
///     .top_bar(|ui| TopAppBar::large_flexible("Inbox").scroll(scroll).show(ui))
///     .show(ui, |ui| ui.text("No messages"));
/// # }
/// ```
#[doc(alias = "CenterAlignedTopAppBar")]
#[doc(alias = "MediumTopAppBar")]
#[doc(alias = "LargeTopAppBar")]
#[doc(alias = "TwoRowsTopAppBar")]
#[must_use = "call `show` to add the bar"]
pub struct TopAppBar<'a> {
    title: Rc<str>,
    subtitle: Option<Rc<str>>,
    lower: Option<LowerRow>,
    centered: bool,
    height: Option<f32>,
    collapsed_height: f32,
    padding: Insets,
    navigation_icon: Option<Slot<'a>>,
    actions: Option<Slot<'a>>,
    colors: Option<TopAppBarColors>,
    scroll: Option<BarScroll>,
    scrolled: Option<Val<bool>>,
    modifier: Modifier,
}

impl<'a> TopAppBar<'a> {
    fn new(title: impl Into<Rc<str>>, lower: Option<LowerRow>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            lower,
            centered: false,
            height: None,
            collapsed_height: app_bar_small::CONTAINER_HEIGHT,
            padding: Insets::ZERO,
            navigation_icon: None,
            actions: None,
            colors: None,
            scroll: None,
            scrolled: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a bar with one row, 64 dp high.
    pub fn small(title: impl Into<Rc<str>>) -> Self {
        Self::new(title, None)
    }

    /// Creates a bar with a title of medium size in a second row, 112 dp high.
    pub fn medium(title: impl Into<Rc<str>>) -> Self {
        let lower = LowerRow {
            height: [app_bar_medium::CONTAINER_HEIGHT; 2],
            fonts: [app_bar_medium::TITLE_FONT, app_bar_medium_flexible::SUBTITLE_FONT],
            baseline: MEDIUM_BASELINE,
            lines: 1,
        };
        Self::new(title, Some(lower))
    }

    /// Creates a bar with a large title in a second row, 152 dp high.
    pub fn large(title: impl Into<Rc<str>>) -> Self {
        let lower = LowerRow {
            height: [app_bar_large::CONTAINER_HEIGHT; 2],
            fonts: [app_bar_large::TITLE_FONT, app_bar_large_flexible::SUBTITLE_FONT],
            baseline: LARGE_BASELINE,
            lines: 1,
        };
        Self::new(title, Some(lower))
    }

    /// Creates a bar like [`medium`](Self::medium) whose title can have several lines.
    ///
    /// The bar is 112 dp high, or 136 dp with a subtitle, and grows with the title.
    #[doc(alias = "MediumFlexibleTopAppBar")]
    pub fn medium_flexible(title: impl Into<Rc<str>>) -> Self {
        use app_bar_medium_flexible as t;
        let lower = LowerRow {
            height: [t::CONTAINER_HEIGHT, t::LARGE_CONTAINER_HEIGHT],
            fonts: [t::TITLE_FONT, t::SUBTITLE_FONT],
            baseline: MEDIUM_BASELINE,
            lines: usize::MAX,
        };
        Self::new(title, Some(lower))
    }

    /// Creates a bar like [`large`](Self::large) whose title can have several lines.
    ///
    /// The bar is 120 dp high, or 152 dp with a subtitle, and grows with the title.
    #[doc(alias = "LargeFlexibleTopAppBar")]
    pub fn large_flexible(title: impl Into<Rc<str>>) -> Self {
        use app_bar_large_flexible as t;
        let lower = LowerRow {
            height: [t::CONTAINER_HEIGHT, t::LARGE_CONTAINER_HEIGHT],
            fonts: [t::TITLE_FONT, t::SUBTITLE_FONT],
            baseline: LARGE_BASELINE,
            lines: usize::MAX,
        };
        Self::new(title, Some(lower))
    }

    setters!(modifier);
    slots! {
        /// Sets the content at the start of the bar, usually an [`IconButton`](crate::IconButton).
        navigation_icon
        /// Sets the content at the end of the bar, usually several
        /// [`IconButton`](crate::IconButton)s.
        actions
    }

    /// Sets the text below the title.
    pub fn subtitle(mut self, subtitle: impl Into<Rc<str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Centers the title and the subtitle.
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    /// Sets the height of the whole bar in dp, without the safe area.
    #[doc(alias = "expandedHeight")]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Sets the height of the first row of a bar with two rows in dp. The default is 64 dp.
    pub fn collapsed_height(mut self, height: f32) -> Self {
        self.collapsed_height = height;
        self
    }

    /// Sets additional space around the content. By default there is none but the safe area.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: TopAppBarColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets how the bar reacts when the content of the [`Scaffold`](crate::Scaffold) scrolls.
    #[doc(alias = "scrollBehavior")]
    pub fn scroll(mut self, scroll: BarScroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Sets whether content is behind the bar, which changes its color.
    ///
    /// It takes precedence over what [`scroll`](Self::scroll) reports. A bar with two rows that
    /// collapses ignores it, since its color depends on how far it is collapsed.
    pub fn scrolled(mut self, scrolled: impl Into<Val<bool>>) -> Self {
        self.scrolled = Some(scrolled.into());
        self
    }

    /// Adds the bar to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, None));
    }

    /// Adds the bar with your own content instead of the title.
    ///
    /// `title` receives `true` for the second row of the bar and `false` for the first. It runs for
    /// both if the bar collapses. The text of the title is then only the name for screen readers.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, title: impl Fn(&mut Ui<'_>, bool)) {
        ui.component(|ui| self.build(ui, Some(&title)));
    }

    fn build(self, ui: &mut Ui<'_>, custom: Option<&dyn Fn(&mut Ui<'_>, bool)>) {
        let (height, lower_height) = match &self.lower {
            None => (self.height.unwrap_or(app_bar_small::CONTAINER_HEIGHT), 0.0),
            Some(lower) => {
                let whole = lower.height[self.subtitle.is_some() as usize];
                let whole = self.height.unwrap_or(whole);
                (self.collapsed_height, (whole - self.collapsed_height).max(0.0))
            }
        };
        let around = Insets { bottom: 0.0, ..ui.safe_area() } + self.padding;
        dock(ui, self.scroll, around.height() + height + lower_height);

        let colors = self.colors.unwrap_or_else(|| TopAppBarColors::new(&ui.colors()));
        let collapses = self.scroll.filter(|scroll| !scroll.is_pinned());
        let fades = collapses.filter(|_| self.lower.is_some());
        let progress = match fades {
            Some(scroll) => Val::new(move || Easing::FAST_OUT_LINEAR_IN.apply(scroll.collapsed())),
            None => content_behind(ui, self.scroll, self.scrolled),
        };
        let container = move |t| colors.container.lerp(colors.scrolled_container, t);
        let mut modifier = self.modifier;
        if let Some(scroll) = collapses {
            modifier = modifier.draggable(scroll.drag(Axis::Vertical, -1.0));
            if self.lower.is_none() {
                modifier = modifier.inert(scroll.is_gone());
            }
        }
        let (modifier, _) = Surface::new()
            .modifier(modifier)
            .color(progress.map(container))
            .content_color(colors.title)
            .decorate(ui);

        let centered = self.centered;
        let titles = Titles {
            title: self.title,
            subtitle: self.subtitle,
            custom,
            colors: [colors.title, colors.subtitle],
            centered,
            fades,
        };
        let needs_title = self.lower.is_none() || fades.is_some();
        let (navigation_icon, actions) = (self.navigation_icon, self.actions);
        let content = |ui: &mut Ui<'_>| {
            if let Some(icon) = navigation_icon {
                let modifier = Modifier::new().padding(Insets { start: PADDING, ..Insets::ZERO });
                let row = Row::new().modifier(modifier.layout_id(NAVIGATION_ICON));
                ui.with_color(colors.navigation_icon, |ui| row.show(ui, icon));
            }
            if needs_title {
                let fonts = [app_bar_small::TITLE_FONT, app_bar_small::SUBTITLE_FONT];
                titles.show(ui, false, fonts, 1);
            }
            if let Some(actions) = actions {
                let modifier = Modifier::new().padding(Insets { end: PADDING, ..Insets::ZERO });
                let row = Row::new().modifier(modifier.layout_id(ACTIONS));
                ui.with_color(colors.actions, |ui| row.show(ui, actions));
            }
        };
        let inside = |insets: Insets| Modifier::new().padding(insets).clip(Shape::RECT);
        let row = BarRow { height, centered, baseline: None, scroll: None };
        let Some(lower) = self.lower else {
            let row = BarRow { scroll: collapses, ..row };
            return ui.layout(modifier.then(inside(around)), row, content);
        };
        Column::new().modifier(modifier).show(ui, |ui| {
            ui.layout(inside(Insets { bottom: 0.0, ..around }), row, content);
            let row = BarRow {
                height: lower_height,
                centered,
                baseline: Some(lower.baseline),
                scroll: collapses,
            };
            ui.layout(inside(Insets { top: 0.0, ..around }), row, |ui| {
                titles.show(ui, true, lower.fonts, lower.lines);
            });
        });
    }
}

fn content_behind(
    ui: &mut Ui<'_>,
    scroll: Option<BarScroll>,
    scrolled: Option<Val<bool>>,
) -> Val<f32> {
    let is_behind = match (scrolled, scroll) {
        (Some(scrolled), _) => scrolled,
        (None, Some(scroll)) => Val::new(move || scroll.is_over_content()),
        (None, None) => return 0.0.into(),
    };
    let motion = ui.theme().motion.default_effects;
    let target = move || is_behind.get() as u8 as f32;
    ui.component(|ui| {
        let progress = ui.anim(untracked(&target));
        ui.watch(move || progress.animate_to(target(), motion));
        progress.into()
    })
}

struct Titles<'a> {
    title: Rc<str>,
    subtitle: Option<Rc<str>>,
    custom: Option<&'a dyn Fn(&mut Ui<'_>, bool)>,
    colors: [Color; 2],
    centered: bool,
    fades: Option<BarScroll>,
}

const SMALL_TITLE_FADE: Easing = Easing::Cubic([0.8, 0.0, 0.8, 0.15]);

impl Titles<'_> {
    fn show(&self, ui: &mut Ui<'_>, large: bool, fonts: [TypeKey; 2], lines: usize) {
        let mut modifier = Modifier::new().layout_id(TITLE).padding_xy(PADDING, 0.0);
        if let Some(scroll) = self.fades {
            let alpha = move || {
                let collapsed = scroll.collapsed();
                if large { 1.0 - collapsed } else { SMALL_TITLE_FADE.apply(collapsed) }
            };
            let other = move || (scroll.collapsed() < 0.5) != large;
            modifier = modifier.alpha(Val::new(alpha)).inert(Val::new(other));
        }
        let align = if self.centered { TextAlign::Center } else { TextAlign::Start };
        let text = |text: &Rc<str>, i: usize| {
            Text::new(text.clone()).style(fonts[i]).color(self.colors[i]).align(align)
        };
        let cross = if self.centered { Cross::CENTER } else { Cross::START };
        Column::new().modifier(modifier).align(cross).show(ui, |ui| {
            let heading = Semantics::role(Role::Heading);
            if let Some(custom) = self.custom {
                let style = ui.theme().style(fonts[0]);
                let modifier = Modifier::new().semantics(heading.label(self.title.clone()));
                ui.with_content(self.colors[0], style, |ui| {
                    ui.stack(modifier, |ui| custom(ui, large));
                });
            } else {
                let modifier = Modifier::new().semantics(heading);
                text(&self.title, 0).max_lines(lines).modifier(modifier).show(ui);
            }
            if let Some(subtitle) = &self.subtitle {
                text(subtitle, 1).max_lines(1).show(ui);
            }
        });
    }
}

const NAVIGATION_ICON: u32 = 0;
const TITLE: u32 = 1;
const ACTIONS: u32 = 2;

struct BarRow {
    height: f32,
    centered: bool,
    baseline: Option<f32>,
    scroll: Option<BarScroll>,
}

impl Measure for BarRow {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let mut measure = |id: u32, space: f32| {
            let child = cx.find(id);
            let c = c.loose().shrink(space, 0.0);
            (child, child.map_or(Size::ZERO, |child| cx.measure(child, c)))
        };
        let (icon, icon_size) = measure(NAVIGATION_ICON, 0.0);
        let (actions, actions_size) = measure(ACTIONS, 0.0);
        let start = icon_size.width.max(TITLE_INSET);
        let (title, title_size) = measure(TITLE, start + actions_size.width);

        let used = start + title_size.width + actions_size.width;
        let width = if c.max_width.is_finite() { c.max_width } else { used };
        let whole = cx.round(self.height).max(title_size.height);
        let hidden = self.scroll.map_or(0.0, |scroll| scroll.hide(cx, whole));
        let height = whole - hidden;
        let middle = |size: Size| (height - size.height) / 2.0;

        if let Some(icon) = icon {
            cx.place_start(icon, 0.0, middle(icon_size), width);
        }
        if let Some(title) = title {
            let free = width - title_size.width;
            let x = if self.centered { free / 2.0 } else { 0.0 };
            let x = x.max(start).min(free - actions_size.width);
            let y = self.baseline.map_or(middle(title_size), |distance| {
                let below = title_size.height - cx.last_baseline(title).unwrap_or(0.0);
                let space = (distance - below).min(whole - title_size.height).max(0.0);
                height - title_size.height - space
            });
            cx.place_start(title, x, y, width);
        }
        if let Some(actions) = actions {
            cx.place_start(actions, width - actions_size.width, middle(actions_size), width);
        }
        Size::new(width, height)
    }
}

/// A bar at the bottom of a screen with actions and an optional floating action button.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// BottomAppBar::new()
///     .fab(|ui| Fab::new(icons::ADD, "New note").show(ui))
///     .show(ui, |ui| {
///         IconButton::standard(icons::SEARCH, "Search").show(ui);
///         IconButton::standard(icons::DELETE, "Delete").show(ui);
///     });
/// # }
/// ```
#[doc(alias = "FlexibleBottomAppBar")]
#[doc(alias = "docked toolbar")]
#[must_use = "call `show` to add the bar"]
pub struct BottomAppBar<'a> {
    height: f32,
    padding: Insets,
    arrange: Arrange,
    fab: Option<Slot<'a>>,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    scroll: Option<BarScroll>,
    modifier: Modifier,
}

const FAB_PADDING: Insets = Insets::new(0.0, 12.0 - PADDING, 16.0 - PADDING, 0.0);

impl Default for BottomAppBar<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> BottomAppBar<'a> {
    /// Creates a bar that is 80 dp high, with the actions at the start.
    pub fn new() -> Self {
        Self {
            height: bottom_app_bar::CONTAINER_HEIGHT,
            padding: Insets::new(PADDING, PADDING, PADDING, 0.0),
            arrange: Arrange::START,
            fab: None,
            color: None,
            content_color: None,
            scroll: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a bar that is 64 dp high, with the actions spread over its width.
    pub fn flexible() -> Self {
        use docked_toolbar as t;
        Self {
            height: t::CONTAINER_HEIGHT,
            padding: Insets::new(t::CONTAINER_LEADING_SPACE, 0.0, t::CONTAINER_TRAILING_SPACE, 0.0),
            arrange: Arrange::SpaceBetween,
            ..Self::new()
        }
    }

    /// An arrangement for [`arrange`](Self::arrange) that centers the actions with fixed spaces
    /// between them.
    #[doc(alias = "FlexibleFixedHorizontalArrangement")]
    pub const FIXED: Arrange = Arrange::Spaced(docked_toolbar::CONTAINER_MAX_SPACING, 0.0);

    setters!(modifier);
    slots! {
        /// Sets the floating action button at the end of the bar.
        fab
    }

    /// Sets the height in dp, without the safe area.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Sets how the actions share the width. The default is [`Arrange::START`], and
    /// [`Arrange::SpaceBetween`] for [`flexible`](Self::flexible) bars.
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Sets the space around the content.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the color of the container. By default it follows from the theme.
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of the text and the icons. By default it follows from the color of the
    /// container.
    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    /// Sets how the bar reacts when the content of the [`Scaffold`](crate::Scaffold) scrolls.
    #[doc(alias = "scrollBehavior")]
    pub fn scroll(mut self, scroll: BarScroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Adds the bar to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, actions: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, actions));
    }

    fn build(self, ui: &mut Ui<'_>, actions: impl FnOnce(&mut Ui<'_>)) {
        let insets = Insets { top: 0.0, ..ui.safe_area() };
        dock(ui, self.scroll, insets.bottom + self.height);

        let theme = ui.theme();
        let scroll = self.scroll.filter(|scroll| !scroll.is_pinned());
        let mut modifier = self.modifier;
        if let Some(scroll) = scroll {
            modifier = modifier.draggable(scroll.drag(Axis::Vertical, 1.0)).inert(scroll.is_gone());
        }
        let color = theme.color(bottom_app_bar::CONTAINER_COLOR);
        let mut surface = Surface::new()
            .modifier(modifier)
            .color(self.color.unwrap_or_else(|| color.into()))
            .shape(theme.corners(bottom_app_bar::CONTAINER_SHAPE));
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);

        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let bar = cx.measure(0, Constraints { min_height: 0.0, ..c });
            cx.place(0, 0.0, 0.0);
            let hidden = scroll.map_or(0.0, |scroll| scroll.hide(cx, bar.height));
            Size::new(bar.width, bar.height - hidden)
        };
        let row = Modifier::new().fill_width().padding(insets).height(self.height);
        ui.layout(modifier, measure, |ui| {
            ui.with_color(color, |ui| {
                let row = Row::new().modifier(row.padding(self.padding)).arrange(self.arrange);
                row.show(ui, |ui| {
                    let Some(fab) = self.fab else { return actions(ui) };
                    Row::new().weight(1.0).arrange(self.arrange).show(ui, actions);
                    let place = Modifier::new().fill_height().padding(FAB_PADDING);
                    Stack::new().modifier(place).align(Align::TOP_START).show(ui, fab);
                });
            });
        });
    }
}
