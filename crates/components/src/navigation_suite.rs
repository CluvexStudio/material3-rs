use material3_tokens::navigation_rail_collapsed::CONTAINER_WIDTH;
use material3_ui::{
    Arrange, Color, Column, Constraints, Insets, MeasureCx, Modifier, Motion, Size, Ui, Val,
};

use crate::navigation_bar::NavigationBar;
use crate::navigation_drawer::NavigationDrawer;
use crate::navigation_item::{IconPosition, NavigationLabels, RAIL_MARGIN};
use crate::navigation_rail::NavigationRail;
use crate::scaffold::FabPosition;
use crate::setters::{Slot, setters, slots};
use crate::snackbar::UiSnackbars;
use crate::surface::Surface;
use crate::theme::Material;
use crate::window_class::{HeightClass, WidthClass, WindowClass};

const MOTION: Motion = Motion::spring(0.9, 700.0);
const HIDDEN: f32 = 0.005;

const ACTION_SPACE: f32 = 16.0;

const NAVIGATION: u32 = 0;
const ACTION: u32 = 1;
const MESSAGES: u32 = 2;
const CONTENT: u32 = 3;

/// The form in which a [`NavigationSuite`] shows its items.
#[doc(alias = "NavigationSuiteType")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavigationKind {
    /// A [`NavigationBar`] with the icons above the labels.
    Bar,
    /// A [`NavigationBar`] with the icons in front of the labels.
    WideBar,
    /// A collapsed [`NavigationRail`].
    Rail,
    /// An expanded [`NavigationRail`].
    ExpandedRail,
    /// A [`NavigationBar`] with [`NavigationBar::tall`].
    TallBar,
    /// A [`NavigationRail`] with [`NavigationRail::narrow`].
    NarrowRail,
    /// A permanent [`NavigationDrawer`].
    Drawer,
    /// No navigation.
    None,
}

impl NavigationKind {
    /// Returns the form that suits a window.
    ///
    /// It is a bar in compact width, a wide bar in compact height or on a half folded device that
    /// stands on a table, and a rail in all other windows.
    #[doc(alias = "navigationSuiteType")]
    pub fn of(window: WindowClass) -> Self {
        match window {
            WindowClass { width: WidthClass::Compact, .. } => Self::Bar,
            WindowClass { height: HeightClass::Compact, .. }
            | WindowClass { is_tabletop: true, .. } => Self::WideBar,
            _ => Self::Rail,
        }
    }

    /// Returns whether the navigation is at the bottom of the window.
    pub fn is_bar(self) -> bool {
        matches!(self, Self::Bar | Self::WideBar | Self::TallBar)
    }
}

/// A frame for the whole application whose navigation adapts to the size of the window.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let page = ui.remember(|| "Home");
/// NavigationSuite::new(|ui| {
///     for (icon, name) in [(icons::HOME, "Home"), (icons::SEARCH, "Search")] {
///         ui.key(name, |ui| {
///             NavigationItem::new(icon, name)
///                 .selected(page.get() == name)
///                 .on_click(move || page.set(name))
///                 .show(ui);
///         });
///     }
/// })
/// .show(ui, |ui| ui.text(page.get()));
/// # }
/// ```
#[doc(alias = "NavigationSuiteScaffold")]
#[must_use = "call `show` to add the navigation"]
pub struct NavigationSuite<'a> {
    items: Slot<'a>,
    kind: Option<NavigationKind>,
    visible: bool,
    action: Option<Slot<'a>>,
    action_position: FabPosition,
    arrange: Arrange,
    labels: NavigationLabels,
    navigation_color: Option<Val<Color>>,
    navigation_content_color: Option<Val<Color>>,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    modifier: Modifier,
}

impl<'a> NavigationSuite<'a> {
    /// Creates the frame. `items` adds every [`NavigationItem`](crate::NavigationItem).
    pub fn new(items: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        Self {
            items: Box::new(items),
            kind: None,
            visible: true,
            action: None,
            action_position: FabPosition::default(),
            arrange: Arrange::START,
            labels: NavigationLabels::Always,
            navigation_color: None,
            navigation_content_color: None,
            color: None,
            content_color: None,
            modifier: Modifier::new(),
        }
    }

    /// Sets the form of the navigation. By default [`NavigationKind::of`] chooses it.
    #[doc(alias = "layoutType")]
    pub fn kind(mut self, kind: NavigationKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Sets whether the navigation is visible. It slides in and out. The default is `true`.
    #[doc(alias = "NavigationSuiteScaffoldState")]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    slots! {
        /// Sets the main action, usually a [`Fab`](crate::Fab).
        ///
        /// It floats above a bar and is above the items of a rail or a drawer.
        action
    }

    /// Sets the place of the action above a bar. The default is [`FabPosition::End`].
    pub fn action_position(mut self, position: FabPosition) -> Self {
        self.action_position = position;
        self
    }

    /// Sets the vertical place of the items in a rail or a drawer. The default is
    /// [`Arrange::START`].
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Sets which items show their label. The default is [`NavigationLabels::Always`].
    pub fn labels(mut self, labels: NavigationLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Sets the color of the container of the navigation. By default it follows from the theme.
    pub fn navigation_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.navigation_color = Some(color.into());
        self
    }

    /// Sets the color of the text and the icons of the navigation. By default it follows from the
    /// color of its container.
    pub fn navigation_content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.navigation_content_color = Some(color.into());
        self
    }

    /// Sets the color behind the content. By default it is the background color of the theme.
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of the text and the icons of the content. By default it follows from the
    /// color behind the content.
    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    setters!(modifier);

    /// Adds the frame to the interface. `content` is the content beside or above the navigation.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(mut self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let window = ui.window_class();
        let kind = self.kind.unwrap_or_else(|| NavigationKind::of(window));
        let shown = ui.animate(if self.visible { 1.0 } else { 0.0 }, MOTION);
        let is_out = ui.derive(move || shown.get() < HIDDEN).get() && !self.visible;
        let is_there = kind != NavigationKind::None && !is_out;

        let insets = ui.safe_area();
        let around = ui.snackbars();
        let messages = around.inside(ui);
        let rest = match (is_there, kind.is_bar()) {
            (false, _) => insets,
            (true, true) => Insets { bottom: 0.0, ..insets },
            (true, false) => Insets { start: 0.0, ..insets },
        };

        let mut surface = Surface::new()
            .modifier(self.modifier.clone().fill())
            .color(self.color.take().unwrap_or_else(|| ui.colors().background.into()));
        if let Some(color) = self.content_color.take() {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);

        let position = self.action_position;
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let size = c.max();
            let navigation = cx.find(NAVIGATION).map(|i| (i, cx.measure(i, c.loose())));
            let covered = |own: f32, inset: f32| {
                if navigation.is_some() { (own * shown.get()).max(inset).max(0.0) } else { 0.0 }
            };
            let own = navigation.map_or(Size::ZERO, |(_, own)| own);
            let content = cx.find(CONTENT).expect("content is always there");
            let (mut start, mut floor) = (insets.start, size.height - insets.bottom);
            if kind.is_bar() {
                let end = cx.round(size.height - covered(own.height, insets.bottom));
                cx.measure(content, Constraints::fixed(Size::new(size.width, end)));
                cx.place(content, 0.0, 0.0);
                floor = floor.min(end);
                if let Some((i, own)) = navigation {
                    cx.place_start(i, 0.0, size.height - own.height * shown.get(), size.width);
                }
                if let Some(action) = cx.find(ACTION) {
                    let own = cx.measure(action, c.loose().shrink(insets.width(), 0.0));
                    if own.height > 0.0 {
                        floor -= ACTION_SPACE + own.height;
                    }
                    let x = match position {
                        FabPosition::Start => insets.start + ACTION_SPACE,
                        FabPosition::Center => {
                            (size.width - own.width + insets.start - insets.end) / 2.0
                        }
                        _ => size.width - insets.end - ACTION_SPACE - own.width,
                    };
                    cx.place_start(action, x, floor, size.width);
                }
            } else {
                let edge = cx.round(covered(own.width, insets.start));
                let rest = Size::new((size.width - edge).max(0.0), size.height);
                cx.measure(content, Constraints::fixed(rest));
                cx.place_start(content, edge, 0.0, size.width);
                start = start.max(edge);
                if let Some((i, own)) = navigation {
                    cx.place_start(i, own.width * (shown.get() - 1.0), 0.0, size.width);
                }
            }
            let messages = cx.find(MESSAGES).expect("messages always have a place");
            let width = (size.width - start - insets.end).max(0.0);
            let own = cx.measure(messages, Constraints::up_to(Size::new(width, floor.max(0.0))));
            let x = start + (width - own.width) / 2.0;
            cx.place_start(messages, x, floor - own.height, size.width);
            size
        };
        let part = |id: u32| Modifier::new().layout_id(id);
        ui.layout(modifier, measure, |ui| {
            ui.with_color(color, |ui| {
                let visible = self.visible;
                let action = if kind.is_bar() { self.action.take() } else { None };
                if is_there {
                    ui.stack(part(NAVIGATION).inert(!visible), |ui| self.navigation(ui, kind));
                }
                ui.with_safe_area(Insets::ZERO, |ui| {
                    ui.stack(part(MESSAGES), |ui| messages.host_inside(ui, around));
                    if let Some(action) = action {
                        ui.stack(part(ACTION), action);
                    }
                });
                let content_place = part(CONTENT).z_index(-1.0);
                ui.with_safe_area(rest, |ui| {
                    ui.provide(messages, |ui| ui.stack(content_place, content));
                });
            });
        });
    }

    fn navigation(self, ui: &mut Ui<'_>, kind: NavigationKind) {
        let Self { items, action, arrange, labels, .. } = self;
        let (color, content_color) = (self.navigation_color, self.navigation_content_color);
        match kind {
            NavigationKind::Bar | NavigationKind::WideBar | NavigationKind::TallBar => {
                let mut bar = NavigationBar::new().labels(labels);
                match kind {
                    NavigationKind::WideBar => bar = bar.icon_position(IconPosition::Start),
                    NavigationKind::TallBar => bar = bar.tall(),
                    _ => {}
                }
                if let Some(color) = color {
                    bar = bar.color(color);
                }
                if let Some(color) = content_color {
                    bar = bar.content_color(color);
                }
                bar.show(ui, items);
            }
            NavigationKind::Rail | NavigationKind::ExpandedRail | NavigationKind::NarrowRail => {
                let is_expanded = kind == NavigationKind::ExpandedRail;
                let mut bar = NavigationRail::new().arrange(arrange).labels(labels);
                if kind == NavigationKind::NarrowRail {
                    bar = bar.narrow();
                }
                if let Some(color) = color {
                    bar = bar.color(color);
                }
                if let Some(color) = content_color {
                    bar = bar.content_color(color);
                }
                if let Some(action) = action {
                    bar = bar.header(move |ui| {
                        if kind == NavigationKind::NarrowRail {
                            action(ui);
                        } else {
                            in_line(ui, is_expanded, action);
                        }
                    });
                }
                bar.expanded(is_expanded).show(ui, items);
            }
            NavigationKind::Drawer => {
                let mut drawer = NavigationDrawer::permanent().sheet(move |ui| {
                    if let Some(action) = action {
                        ui.stack(Modifier::new().padding(ACTION_SPACE), action);
                    }
                    let place = Modifier::new().weight(1.0);
                    Column::new().arrange(arrange).modifier(place).show(ui, items);
                });
                if let Some(color) = color {
                    drawer = drawer.color(color);
                }
                if let Some(color) = content_color {
                    drawer = drawer.content_color(color);
                }
                drawer.show_sheet(ui);
            }
            NavigationKind::None => {}
        }
    }
}

fn in_line(ui: &mut Ui<'_>, is_expanded: bool, action: Slot<'_>) {
    let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
        let own = cx.measure(0, c.loose());
        let middle = (CONTAINER_WIDTH - own.width) / 2.0;
        let start = if is_expanded { middle.max(RAIL_MARGIN) } else { middle };
        let width = (start + own.width).max(CONTAINER_WIDTH);
        cx.place_start(0, start, 0.0, width);
        Size::new(width, own.height)
    };
    ui.layout(Modifier::new(), measure, |ui| ui.stack(Modifier::new(), action));
}
