use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::navigation_drawer as drawer;
use material3_ui::{
    Anchored, Axis, BackGesture, Color, Column, Constraints, Drag, Easing, FocusMove, Insets,
    Interaction, Layer, MeasureCx, Modifier, Motion, Point, Role, Row, Semantics, Shape, Size,
    Stack, State, Ui, Val, move_focus,
};

use crate::badge::Badge;
use crate::dragged::Wishes;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::navigation_item::{
    ICON_SIZE, Kind, NavigationItem, NavigationItemColors, NavigationLabels, Place,
};
use crate::scrim::Scrim;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::{Content, Material};

const MIN_WIDTH: f32 = 240.0;
const FLING: f32 = 400.0;

const ITEM_PADDING: Insets = Insets::new(16.0, 0.0, 24.0, 0.0);
const ITEM_SPACE: f32 = 12.0;
const ITEM_MARGIN: f32 = 12.0;

pub(crate) const BACK_SHRINK: Size = Size::new(24.0, 48.0);
const BACK_GROW: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
enum Behavior {
    Modal,
    Dismissible,
    Permanent,
}

/// A sheet with destinations that comes from the start of the window.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| false);
/// NavigationDrawer::modal(is_open.get())
///     .on_change(move |open| is_open.set(open))
///     .sheet(|ui| {
///         NavigationItem::new(icons::INBOX, "Inbox").selected(true).show(ui);
///         NavigationItem::new(icons::SEND, "Sent").show(ui);
///     })
///     .show(ui, |ui| {
///         IconButton::standard(icons::MENU, "Menu").on_click(move || is_open.set(true)).show(ui);
///     });
/// # }
/// ```
#[doc(alias = "ModalNavigationDrawer")]
#[doc(alias = "DismissibleNavigationDrawer")]
#[doc(alias = "PermanentNavigationDrawer")]
#[doc(alias = "ModalDrawerSheet")]
#[must_use = "call `show` to add the drawer"]
#[doc(alias = "DismissibleDrawerSheet")]
#[doc(alias = "PermanentDrawerSheet")]
pub struct NavigationDrawer<'a> {
    behavior: Behavior,
    open: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
    sheet: Option<Slot<'a>>,
    width: Option<f32>,
    gestures: bool,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    shape: Option<Val<Shape>>,
    scrim_color: Option<Color>,
    modifier: Modifier,
}

impl<'a> NavigationDrawer<'a> {
    fn new(behavior: Behavior, open: bool) -> Self {
        Self {
            behavior,
            open,
            on_change: None,
            sheet: None,
            width: None,
            gestures: true,
            color: None,
            content_color: None,
            shape: None,
            scrim_color: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a drawer in front of the content, with a scrim behind it.
    pub fn modal(open: bool) -> Self {
        Self::new(Behavior::Modal, open)
    }

    /// Creates a drawer that pushes the content aside while it is open.
    pub fn dismissible(open: bool) -> Self {
        Self::new(Behavior::Dismissible, open)
    }

    /// Creates a drawer that is always visible beside the content.
    pub fn permanent() -> Self {
        Self::new(Behavior::Permanent, true)
    }

    /// Calls `f` with `true` or `false` when the user opens or closes the drawer.
    ///
    /// The user can drag it, click on the scrim or use the back gesture.
    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    slots! {
        /// Sets the content of the drawer, usually several [`NavigationItem`]s.
        sheet
    }

    /// Sets the width of the drawer in dp. By default it follows from the content, up to 360 dp.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets whether the drawer can be dragged and closed with a click on the scrim. The default is
    /// `true`.
    #[doc(alias = "gesturesEnabled")]
    pub fn gestures(mut self, enabled: bool) -> Self {
        self.gestures = enabled;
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
    /// A [`NavigationItem`] has colors of its own.
    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the color of the scrim behind a modal drawer. By default it follows from the theme.
    pub fn scrim_color(mut self, color: Color) -> Self {
        self.scrim_color = Some(color);
        self
    }

    setters!(modifier);

    /// Adds the drawer to the interface, together with the content of the screen beside or behind
    /// it.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    #[track_caller]
    pub(crate) fn show_sheet(mut self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.sheet_of(ui).show(ui, [Modifier::new(), Modifier::new()]));
    }

    fn sheet_of(&mut self, ui: &Ui<'_>) -> Sheet<'a> {
        let theme = ui.theme();
        let (color, shape) = if self.behavior == Behavior::Modal {
            (drawer::MODAL_CONTAINER_COLOR, theme.corners(drawer::CONTAINER_SHAPE).into())
        } else {
            (drawer::STANDARD_CONTAINER_COLOR, Shape::RECT)
        };
        Sheet {
            content: self.sheet.take(),
            width: self.width,
            color: self.color.take().unwrap_or_else(|| theme.color(color).into()),
            content_color: self.content_color.take(),
            shape: self.shape.take().unwrap_or_else(|| shape.into()),
        }
    }

    fn build(mut self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let (theme, sheet) = (ui.theme(), self.sheet_of(ui));
        let (open, is_modal) = (self.open, self.behavior == Behavior::Modal);
        let (show, hide) = (theme.motion.default_spatial, theme.motion.fast_effects);
        let is_permanent = self.behavior == Behavior::Permanent;
        let slide = (!is_permanent).then(|| Slide::new(ui, open, show, hide));
        let close = self.on_change.clone();
        let can_close = open && !is_permanent && close.is_some();
        let back = ui.on_back(can_close, move || close.iter().for_each(|f| f(false)));
        let mut modifier = self.modifier.fill();
        if let Some((slide, f)) = slide.zip(self.on_change.clone()).filter(|_| self.gestures) {
            modifier = modifier.draggable(slide.drag(show, f));
        }
        if is_modal {
            keep_focus(ui, open);
        }

        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| match slide {
            Some(slide) => slide.measure(cx, c),
            None => side_by_side(cx, c),
        };
        ui.layout(modifier, measure, |ui| {
            let [outer, inner] =
                slide.map_or_else(Default::default, |s| s.modifiers(back, BACK_GROW));
            let outer = Modifier::new().layout_id(SHEET).then(outer);
            let show_sheet = |ui: &mut Ui<'_>| sheet.show(ui, [outer, inner]);
            let show_content = |ui: &mut Ui<'_>| {
                let (place, area) = match slide {
                    Some(_) if is_modal => (Modifier::new().inert(open), ui.safe_area()),
                    Some(slide) => (Modifier::new().offset(slide.end()), ui.safe_area()),
                    None => (Modifier::new(), Insets { start: 0.0, ..ui.safe_area() }),
                };
                let content = |ui: &mut Ui<'_>| {
                    Stack::new().modifier(place).stretch().show(ui, content);
                };
                ui.with_safe_area(area, content);
            };
            let Some(slide) = slide.filter(|_| is_modal) else {
                show_sheet(ui);
                return show_content(ui);
            };
            show_content(ui);
            let mut scrim = Scrim::new(slide.visibility()).color(self.scrim_color);
            if let Some(f) = self.on_change.filter(|_| open && self.gestures) {
                scrim = scrim.on_click(ui.label(Label::CloseDrawer), move || f(false));
            }
            scrim.show(ui);
            show_sheet(ui);
        });
    }
}

fn side_by_side(cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
    let sheet = cx.find(SHEET);
    let own = sheet.map_or(Size::ZERO, |sheet| cx.measure(sheet, c.loose()));
    let rest = c.shrink(own.width, 0.0);
    let mut size = Size::new(c.min_width.max(own.width), c.min_height.max(own.height));
    for i in (0..cx.len()).filter(|i| Some(*i) != sheet) {
        let other = cx.measure(i, rest);
        size = Size::new(size.width.max(own.width + other.width), size.height.max(other.height));
    }
    for i in 0..cx.len() {
        let start = if Some(i) == sheet { 0.0 } else { own.width };
        cx.place_start(i, start, 0.0, size.width);
    }
    size
}

pub(crate) const SHEET: u32 = 0;

struct Sheet<'a> {
    content: Option<Slot<'a>>,
    width: Option<f32>,
    color: Val<Color>,
    content_color: Option<Val<Color>>,
    shape: Val<Shape>,
}

impl Sheet<'_> {
    fn show(self, ui: &mut Ui<'_>, [outer, inner]: [Modifier; 2]) {
        let insets = Insets { end: 0.0, ..ui.safe_area() };
        let modifier = match self.width {
            Some(width) => outer.width(width),
            None => outer.width_in(MIN_WIDTH, drawer::CONTAINER_WIDTH),
        };
        let label = ui.label(Label::NavigationMenu);
        let mut surface = Surface::new()
            .modifier(modifier.fill_height())
            .color(self.color)
            .shape(self.shape)
            .semantics(Semantics::role(Role::Navigation).label(label));
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);
        let place = Place { kind: Kind::Drawer, labels: NavigationLabels::Always };
        Column::new().modifier(modifier.then(inner).padding(insets)).show(ui, |ui| {
            ui.with_safe_area(Insets::ZERO, |ui| {
                ui.with_color(color, |ui| {
                    ui.provide(place, |ui| self.content.into_iter().for_each(|f| f(ui)));
                });
            });
        });
    }
}

fn keep_focus(ui: &mut Ui<'_>, open: bool) {
    let (before, now) = (ui.remember(|| None::<Interaction>), ui.focused());
    ui.effect(open, move || {
        if open {
            before.set(now);
            if now.is_some_and(Interaction::is_focus_visible) {
                move_focus(FocusMove::First);
            }
        } else if let Some(interaction) = before.peek() {
            interaction.request_focus();
        }
    });
}

#[derive(Clone, Copy)]
pub(crate) struct Slide {
    open: bool,
    position: Anchored<bool>,
    dragging: Interaction,
    size: State<Size>,
    rtl: bool,
    wishes: Wishes,
}

impl Slide {
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>, open: bool, show: Motion, hide: Motion) -> Self {
        ui.component(|ui| {
            let position = ui.anchored(open).thresholds(|distance| distance / 2.0, FLING);
            ui.effect((), move || {
                position.set_anchors([(false, -drawer::CONTAINER_WIDTH), (true, 0.0)]);
            });
            let wishes = Wishes::new(ui, position, open, if open { show } else { hide });
            let (dragging, size) = (ui.interaction(), ui.remember(|| Size::ZERO));
            Self { open, position, dragging, size, rtl: ui.is_rtl(), wishes }
        })
    }

    pub fn is_present(self, ui: &mut Ui<'_>) -> bool {
        let position = self.position;
        self.open || ui.derive(move || position.target() || position.settled()).get()
    }

    pub fn drag(self, motion: Motion, on_change: Rc<dyn Fn(bool)>) -> Drag {
        let Self { position, open, dragging, rtl, wishes, .. } = self;
        position.draggable(Axis::Horizontal, rtl, motion).interaction(dragging).on_end(
            move |velocity| {
                let velocity = if rtl { -velocity.x } else { velocity.x };
                let target = position.release(velocity, motion);
                if target != open {
                    wishes.add();
                    on_change(target);
                }
            },
        )
    }

    pub fn measure(self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (mut size, sheet) = (c.min(), cx.find(SHEET));
        for i in (0..cx.len()).filter(|i| Some(*i) != sheet) {
            let own = cx.measure(i, c);
            size = Size::new(size.width.max(own.width), size.height.max(own.height));
            cx.place(i, 0.0, 0.0);
        }
        if let Some(sheet) = sheet {
            let own = cx.measure(sheet, c.loose());
            cx.place_start(sheet, 0.0, 0.0, size.width);
            if !cx.is_intrinsic() {
                self.size.set(own);
                self.position.set_anchors([(false, -own.width), (true, 0.0)]);
            }
        }
        size
    }

    pub fn visibility(self) -> Val<f32> {
        Val::new(move || self.position.progress(false, true))
    }

    fn end(self) -> Val<Point> {
        Val::new(move || Point::new(self.size.get().width + self.position.offset(), 0.0))
    }

    pub fn modifiers(self, back: BackGesture, grow: f32) -> [Modifier; 2] {
        let place = Val::new(move || Point::new(self.position.offset(), 0.0));
        let layer = |i: usize| Val::new(move || self.layers(back, grow)[i]);
        [
            Modifier::new().inert(!self.open).offset(place).layer(layer(0)),
            Modifier::new().layer(layer(1)),
        ]
    }

    fn layers(self, back: BackGesture, grow: f32) -> [Layer; 2] {
        if self.position.progress(false, true) <= 0.0 {
            return [Layer::alpha(0.0); 2];
        }
        let size = self.size.get();
        if back.progress() > 0.0 {
            return preview_back(back, size, grow, self.rtl);
        }
        let stretch = 1.0 + self.position.offset().max(0.0) / size.width.max(1.0);
        let origin = Point::new(if self.rtl { 0.0 } else { 1.0 }, 0.0);
        [stretch, 1.0 / stretch].map(|x| Layer {
            scale: Point::new(x, 1.0),
            origin,
            ..Layer::default()
        })
    }
}

pub(crate) fn preview_back(back: BackGesture, size: Size, grow: f32, rtl: bool) -> [Layer; 2] {
    const EASING: Easing = Easing::Cubic([0.1, 0.1, 0.0, 1.0]);
    let progress = EASING.apply(back.progress());
    let is_near = back.is_from_left() != rtl;
    let wider = if is_near { grow.min(size.width) } else { -BACK_SHRINK.width.min(size.width) };
    let x = 1.0 + progress * wider / size.width.max(1.0);
    let y = 1.0 - progress * BACK_SHRINK.height.min(size.height) / size.height.max(1.0);
    let [start, end] = if rtl { [1.0, 0.0] } else { [0.0, 1.0] };
    let layer = |x: f32, y: f32, origin: Point| Layer {
        scale: Point::new(x, y),
        origin,
        ..Layer::default()
    };
    [layer(x, y, Point::new(start, 0.5)), layer(y / x.max(0.01), 1.0, Point::new(end, 0.0))]
}

/// A destination in a sheet of your own that looks like the one of a [`NavigationDrawer`].
///
/// In a [`NavigationDrawer`], a [`NavigationItem`] looks the same and has the usual margin.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// NavigationDrawerItem::new("Inbox").icon(icons::INBOX).badge("24").selected(true).show(ui);
/// NavigationDrawerItem::new("Sent").icon(icons::SEND).show(ui);
/// # }
/// ```
#[must_use = "call `show` to add the item"]
pub struct NavigationDrawerItem {
    icon: Option<IconSource>,
    label: Rc<str>,
    badge: Option<Badge>,
    selected: bool,
    colors: Option<NavigationItemColors>,
    modifier: Modifier,
    enabled: bool,
    interaction: Option<Interaction>,
    on_click: Option<Rc<dyn Fn()>>,
}

impl NavigationDrawerItem {
    /// Creates an item with a label.
    pub fn new(label: impl Into<Rc<str>>) -> Self {
        Self::from(NavigationItem::text(label))
    }

    /// Sets the icon in front of the label.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets the text at the end of the item, for example the number of new messages.
    pub fn badge(mut self, badge: impl Into<Badge>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Sets whether the item is the current destination. The default is `false`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

    pub(crate) fn within_drawer(mut self, ui: &mut Ui<'_>, custom_icon: Option<Slot<'_>>) {
        self.modifier = Modifier::new().padding_xy(ITEM_MARGIN, 0.0).then(self.modifier);
        self.build(ui, custom_icon);
    }

    fn build(self, ui: &mut Ui<'_>, custom_icon: Option<Slot<'_>>) {
        let theme = ui.theme();
        let colors = self.colors.unwrap_or_else(|| NavigationItemColors::new(&theme.colors));
        let icon_color = colors.icon(self.selected, self.enabled);
        let label_color = colors.label(self.selected, self.enabled, true);

        let mut semantics =
            Semantics::role(Role::Tab).selected(self.selected).label(self.label.clone());
        semantics.value = self.badge.as_ref().and_then(Badge::words);
        let height = drawer::ACTIVE_INDICATOR_HEIGHT;
        let mut surface = Surface::new()
            .modifier(self.modifier.height_in(height, f32::INFINITY).fill_width())
            .color(if self.selected { colors.indicator } else { Color::TRANSPARENT })
            .shape(Shape::PILL)
            .enabled(self.enabled)
            .click(self.on_click)
            .semantics(semantics);
        if let Some(interaction) = self.interaction {
            surface = surface.interaction(interaction);
        }
        let (modifier, _) = surface.decorate(ui);
        Row::new().modifier(modifier.padding(ITEM_PADDING)).spaced(ITEM_SPACE).show(ui, |ui| {
            if let Some(icon) = custom_icon {
                let content = Content {
                    color: icon_color.into(),
                    style: ui.text_style(),
                    icon_size: ICON_SIZE,
                };
                ui.provide(content, icon);
            } else if let Some(icon) = self.icon {
                Icon::new(icon).size(ICON_SIZE).tint(icon_color).show(ui);
            }
            Text::new(self.label).color(label_color).modifier(Modifier::new().weight(1.0)).show(ui);
            if let Some(badge) = self.badge {
                match badge.text() {
                    Some(text) => Text::new(text.clone()).color(label_color).no_wrap().show(ui),
                    None => badge.show(ui),
                }
            }
        });
    }
}

impl From<NavigationItem> for NavigationDrawerItem {
    fn from(item: NavigationItem) -> Self {
        Self {
            icon: item.icon,
            label: item.label,
            badge: item.badge,
            selected: item.selected,
            colors: item.colors,
            modifier: item.modifier,
            enabled: item.enabled,
            interaction: item.interaction,
            on_click: item.on_click,
        }
    }
}
