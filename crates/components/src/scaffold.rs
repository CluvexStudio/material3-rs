use std::rc::Rc;

use material3_ui::{
    Axis, Color, Constraints, Insets, MeasureCx, Modifier, NestedScroll, ScrollSource, Size, State,
    Ui, Val,
};

use crate::bar_scroll::BarScroll;
use crate::setters::{Slot, setters, slots};
use crate::snackbar::UiSnackbars;
use crate::surface::Surface;
use crate::theme::Material;

/// The place of the floating action button in a [`Scaffold`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabPosition {
    /// At the start, above the bottom bar.
    Start,
    /// In the middle, above the bottom bar.
    Center,
    /// At the end, above the bottom bar.
    #[default]
    End,
    /// At the end, over the bottom bar.
    EndOverlay,
}

const FAB_SPACING: f32 = 16.0;

const TOP_BAR: u32 = 0;
const BOTTOM_BAR: u32 = 1;
const SNACKBAR: u32 = 2;
const FAB: u32 = 3;
const CONTENT: u32 = 4;

#[derive(Clone, Copy, PartialEq)]
struct Dock {
    scroll: State<Option<BarScroll>>,
    space: State<Option<f32>>,
}

impl Dock {
    #[track_caller]
    fn new(ui: &mut Ui<'_>) -> Self {
        ui.component(|ui| Self { scroll: ui.remember(|| None), space: ui.remember(|| None) })
    }

    fn measure(self, cx: &mut MeasureCx<'_>, id: u32, c: Constraints, inset: f32) -> (f32, f32) {
        let bar = cx.find(id).map_or(Size::ZERO, |bar| cx.measure(bar, c));
        let hidden = self.scroll.peek().map_or(0.0, BarScroll::hidden);
        let whole = cx.round(bar.height + cx.round(hidden)).max(inset);
        if !cx.is_intrinsic() {
            self.space.set(Some(whole));
        }
        (bar.height.max(inset), whole)
    }
}

#[track_caller]
pub(crate) fn dock(ui: &mut Ui<'_>, scroll: Option<BarScroll>, height: f32) {
    ui.component(|ui| {
        let Some(dock) = ui.local::<Dock>().map(|dock| *dock) else { return };
        if dock.space.peek().is_none() {
            dock.space.set(Some(height));
        }
        connect(ui, dock.scroll, scroll);
    });
}

#[derive(Clone, Copy, PartialEq)]
struct Floating(State<Option<BarScroll>>);

#[track_caller]
pub(crate) fn float(ui: &mut Ui<'_>, scroll: Option<BarScroll>) {
    ui.component(|ui| {
        if let Some(floating) = ui.local::<Floating>() {
            connect(ui, floating.0, scroll);
        }
    });
}

fn connect(ui: &mut Ui<'_>, place: State<Option<BarScroll>>, scroll: Option<BarScroll>) {
    if scroll.is_some() {
        place.set(scroll);
        ui.on_dispose(move || {
            place.update(|current| *current = current.filter(|c| Some(*c) != scroll));
        });
    }
}

struct Bars([State<Option<BarScroll>>; 3]);

impl Bars {
    fn iter(&self) -> impl Iterator<Item = BarScroll> {
        self.0.iter().filter_map(|scroll| scroll.peek())
    }
}

impl NestedScroll for Bars {
    fn pre_scroll(&self, axis: Axis, delta: f32, source: ScrollSource) -> f32 {
        delta - self.iter().fold(delta, |left, bar| left - bar.pre_scroll(axis, left, source))
    }

    fn post_scroll(&self, axis: Axis, consumed: f32, left: f32, source: ScrollSource) -> f32 {
        left - self
            .iter()
            .fold(left, |left, bar| left - bar.post_scroll(axis, consumed, left, source))
    }

    fn post_fling(&self, axis: Axis, left: f32) -> f32 {
        let used = self.iter().map(|bar| bar.post_fling(axis, left)).filter(|used| *used != 0.0);
        used.last().unwrap_or(0.0)
    }
}

/// The frame of a screen, with places for bars, a floating action button and snackbars.
///
/// The content fills the whole scaffold, also behind the bars. Their space is part of
/// [`Ui::safe_area`] in the content, unless [`Scaffold::padded`] is set. The bars can follow the
/// scrolling of the content with a [`BarScroll`].
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Scaffold::new()
///     .top_bar(|ui| TopAppBar::small("Notes").show(ui))
///     .fab(|ui| Fab::new(icons::ADD, "New note").show(ui))
///     .show(ui, |ui| {
///         let edges = ui.safe_area();
///         LazyList::column(20).padding(edges).show(ui, |ui, i| {
///             ListItem::new(format!("Note {}", i + 1)).show(ui);
///         });
///     });
/// # }
/// ```
#[must_use = "call `show` to add the scaffold"]
pub struct Scaffold<'a> {
    top_bar: Option<Slot<'a>>,
    bottom_bar: Option<Slot<'a>>,
    snackbar: Option<Slot<'a>>,
    fab: Option<Slot<'a>>,
    fab_position: FabPosition,
    padded: bool,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    modifier: Modifier,
}

impl Default for Scaffold<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Scaffold<'a> {
    /// Creates a scaffold without bars.
    pub fn new() -> Self {
        Self {
            top_bar: None,
            bottom_bar: None,
            snackbar: None,
            fab: None,
            fab_position: FabPosition::default(),
            padded: false,
            color: None,
            content_color: None,
            modifier: Modifier::new(),
        }
    }

    setters!(modifier);
    slots! {
        /// Sets the bar at the top, usually a [`TopAppBar`](crate::TopAppBar).
        top_bar
        /// Sets the bar at the bottom, for example a [`NavigationBar`](crate::NavigationBar).
        bottom_bar
        /// Sets the content in the place for snackbars.
        ///
        /// By default the scaffold shows the messages of [`Snackbars`](crate::Snackbars) there.
        snackbar
        /// Sets the floating action button. It keeps 16 dp from the edges and the bottom bar.
        fab
    }

    /// Sets the place of the floating action button. The default is [`FabPosition::End`].
    pub fn fab_position(mut self, position: FabPosition) -> Self {
        self.fab_position = position;
        self
    }

    /// Places the content between the bars instead of behind them.
    pub fn padded(mut self) -> Self {
        self.padded = true;
        self
    }

    /// Sets the color of the container. By default it is the background color of the theme.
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

    /// Adds the scaffold to the interface. `content` is the content of the screen.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let insets = ui.safe_area();
        let around = ui.snackbars();
        let messages = if self.snackbar.is_none() { around.inside(ui) } else { around };
        let (top, bottom) = (Dock::new(ui), Dock::new(ui));
        let floating = Floating(ui.remember(|| None));
        let mut surface = Surface::new()
            .modifier(self.modifier)
            .color(self.color.unwrap_or_else(|| ui.colors().background.into()));
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);

        let part = |id: u32| Modifier::new().layout_id(id);
        let (padded, fab_position) = (self.padded, self.fab_position);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let size = c.max();
            let c = c.loose();
            let (above, above_whole) = top.measure(cx, TOP_BAR, c, insets.top);
            let (below, below_whole) = bottom.measure(cx, BOTTOM_BAR, c, insets.bottom);
            if let Some(bar) = cx.find(TOP_BAR) {
                cx.place_start(bar, 0.0, 0.0, size.width);
            }
            if let Some(bar) = cx.find(BOTTOM_BAR) {
                cx.place_start(bar, 0.0, size.height - cx.size(bar).height, size.width);
            }

            let above_insets = c.shrink(insets.width(), insets.bottom);
            let middle = |width: f32| (size.width - width + insets.start - insets.end) / 2.0;
            let mut floor = size.height - below;
            if let Some(fab) = cx.find(FAB) {
                let button = cx.measure(fab, above_insets);
                if button.width > 0.0 && button.height > 0.0 {
                    if fab_position == FabPosition::EndOverlay {
                        floor = size.height - insets.bottom;
                    }
                    floor -= FAB_SPACING + button.height;
                    let x = match fab_position {
                        FabPosition::Start => insets.start + FAB_SPACING,
                        FabPosition::Center => middle(button.width),
                        _ => size.width - insets.end - FAB_SPACING - button.width,
                    };
                    cx.place_start(fab, x, floor, size.width);
                }
            }
            if let Some(snackbar) = cx.find(SNACKBAR) {
                let bar = cx.measure(snackbar, above_insets);
                cx.place_start(snackbar, middle(bar.width), floor - bar.height, size.width);
            }

            let content = cx.find(CONTENT).expect("content is always there");
            if padded {
                let free = Constraints::fixed(size).shrink(insets.width(), above + below);
                cx.measure(content, free);
                cx.place_start(content, insets.start, above, size.width);
            } else {
                let hidden = [above_whole - above, below_whole - below];
                let height = size.height + hidden[0] + hidden[1];
                cx.measure(content, Constraints::fixed(Size::new(size.width, height)));
                cx.place(content, 0.0, -hidden[0]);
            }
            size
        };
        let parts = |ui: &mut Ui<'_>| {
            ui.with_color(color, |ui| {
                if let Some(bar) = self.top_bar {
                    ui.provide(top, |ui| ui.stack(part(TOP_BAR), bar));
                }
                ui.with_safe_area(Insets::ZERO, |ui| {
                    ui.stack(part(SNACKBAR), |ui| match self.snackbar {
                        Some(snackbar) => snackbar(ui),
                        None => messages.host_inside(ui, around),
                    });
                });
                if let Some(bar) = self.bottom_bar {
                    ui.provide(bottom, |ui| ui.stack(part(BOTTOM_BAR), bar));
                }
                ui.with_safe_area(Insets::ZERO, |ui| {
                    if let Some(fab) = self.fab {
                        ui.provide(floating, |ui| ui.stack(part(FAB), fab));
                    }
                });
                let covered = if padded {
                    Insets::ZERO
                } else {
                    Insets {
                        top: top.space.get().unwrap_or(insets.top),
                        bottom: bottom.space.get().unwrap_or(insets.bottom),
                        ..insets
                    }
                };
                let scroll = Rc::new(Bars([top.scroll, bottom.scroll, floating.0]));
                let modifier = part(CONTENT).z_index(-1.0).nested_scroll(scroll);
                ui.with_safe_area(covered, |ui| ui.stack(modifier, content));
            });
        };
        ui.layout(modifier, measure, |ui| ui.provide(messages, parts));
    }
}
