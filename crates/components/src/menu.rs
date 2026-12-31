use std::rc::Rc;

use material3_tokens::{TypeKey, list, menu, segmented_menu, standard_menu, vibrant_menu};
use material3_ui::{
    Align, Color, Column, Corners, FocusMove, Insets, Interaction, Key, KeyEvent, Layer, Modifier,
    Placement, Point, Popup, Rect, Role, Row, ScrollState, Semantics, Shape, Size, Stack, State,
    Ui, Val, move_focus,
};

use crate::button::{Toggling, toggling_click};
use crate::color::ColorScheme;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::{Content, Material};

const CLOSED_SCALE: f32 = 0.8;
const VERTICAL_MARGIN: f32 = 48.0;
const HORIZONTAL_MARGIN: f32 = 8.0;
const VERTICAL_PADDING: f32 = 8.0;
const MIN_WIDTH: f32 = 112.0;
const MAX_WIDTH: f32 = 280.0;
const GROUP_PADDING: f32 = 2.0;
const GROUP_LABEL_HEIGHT: f32 = 32.0;
const GROUP_LABEL_PADDING: Insets = Insets::new(12.0, 0.0, 4.0, 0.0);

/// The side of an element at which its [`Menu`] opens.
///
/// If there is not enough space, the menu opens at the opposite side.
#[doc(alias = "MenuAnchorPosition")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPosition {
    /// Below the element.
    #[default]
    Below,
    /// Above the element.
    Above,
    /// Before the element in the direction of reading.
    Start,
    /// Behind the element in the direction of reading.
    End,
}

impl MenuPosition {
    pub(crate) fn place(self, p: &Placement, offset: Point, margin: Point) -> Point {
        let (anchor, area, size) = (p.anchor, p.area, p.size);
        let (before, after) = (anchor.x0 - size.width, anchor.x1);
        let mut x = match self {
            Self::Below | Self::Above => [anchor.x0, anchor.x1 - size.width],
            Self::Start => [before, after],
            Self::End => [after, before],
        };
        if p.rtl {
            x.reverse();
        }
        let (above, below) = (anchor.y0 - size.height, anchor.y1);
        let over = anchor.y0 - size.height / 2.0;
        let y: &[f32] = match self {
            Self::Below => &[below, above, over],
            Self::Above => &[above, below, over],
            Self::Start | Self::End => &[anchor.y0, anchor.y1 - size.height],
        };
        let shift = if p.rtl { -offset.x } else { offset.x };
        let center = anchor.center();
        Point::new(
            fit(&x, shift, size.width, (area.x0, area.x1), center.x, margin.x),
            fit(y, offset.y, size.height, (area.y0, area.y1), center.y, margin.y),
        )
    }
}

fn fit(
    places: &[f32],
    offset: f32,
    extent: f32,
    (start, end): (f32, f32),
    anchor: f32,
    margin: f32,
) -> f32 {
    let (first, last) = (start + margin, end - margin - extent);
    let mut places = places.iter().map(|place| place + offset);
    if let Some(place) = places.find(|place| (first..=last).contains(place)) {
        return place;
    }
    let middle = (start + end) / 2.0;
    if first >= last {
        return middle - extent / 2.0;
    }
    let edge = if anchor < middle { start } else { end - extent };
    (edge + offset).min(last).max(first)
}

fn origin(anchor: Rect, menu: Rect) -> Point {
    let along = |(from, to): (f32, f32), (start, end): (f32, f32)| {
        if start >= to {
            0.0
        } else if end <= from {
            1.0
        } else {
            let shared = (from.max(start) + to.min(end)) / 2.0;
            (shared - start) / (end - start).max(f32::MIN_POSITIVE)
        }
    };
    Point::new(
        along((anchor.x0, anchor.x1), (menu.x0, menu.x1)),
        along((anchor.y0, anchor.y1), (menu.y0, menu.y1)),
    )
}

#[derive(Clone, PartialEq)]
struct MenuScope {
    on_dismiss: State<Option<Rc<dyn Fn()>>>,
    outer: Option<Rc<MenuScope>>,
    vibrant: bool,
    modal: bool,
    groups: Siblings,
    scroll: ScrollState,
    view: State<Rect>,
}

impl MenuScope {
    fn finish(&self) {
        if let Some(on_dismiss) = self.on_dismiss.peek() {
            on_dismiss();
        }
        self.outer.iter().for_each(|outer| outer.finish());
    }

    fn start_at(&self, item: Interaction, bounds: Rect) {
        let (view, viewport) = (self.view.peek(), self.scroll.viewport());
        if viewport > 0.0 {
            let scale = view.height() / viewport;
            self.scroll.scroll_by((bounds.center().y - view.center().y) / scale);
        }
        if self.modal {
            item.request_focus();
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct GroupScope(Siblings);

#[derive(Clone, Copy, PartialEq)]
struct Siblings(State<Vec<(Interaction, f32)>>);

impl Siblings {
    #[track_caller]
    fn join(self, ui: &mut Ui<'_>, me: Interaction) -> Modifier {
        let Self(all) = self;
        ui.on_dispose(move || {
            all.update(|all| all.retain(|(other, _)| *other != me));
        });
        Modifier::new().on_placed(move |bounds| {
            let mut next = all.peek();
            next.retain(|(other, _)| *other != me);
            let at = next.partition_point(|(_, top)| *top < bounds.y0);
            next.insert(at, (me, bounds.y0));
            all.set(next);
        })
    }

    fn ends(self, me: Interaction) -> (bool, bool) {
        self.0.with(|all| {
            let is_me = |other: Option<&(Interaction, f32)>| other.is_none_or(|(i, _)| *i == me);
            (is_me(all.first()), is_me(all.last()))
        })
    }
}

fn round_ends((top, bottom): (bool, bool), outer: Corners, inner: Corners) -> Corners {
    let corners = [top, top, bottom, bottom].map(|round| if round { outer } else { inner });
    Corners {
        dp: std::array::from_fn(|i| corners[i].dp[i]),
        full: std::array::from_fn(|i| corners[i].full[i]),
    }
}

#[derive(Clone, Copy)]
struct FieldMenu {
    overhang: f32,
    modal: bool,
}

impl FieldMenu {
    fn max_size(self, p: &Placement) -> Size {
        let (above, below) = (p.anchor.y0 - self.overhang - p.area.y0, p.area.y1 - p.anchor.y1);
        let height = above.max(below).min(p.area.height() - VERTICAL_MARGIN) - VERTICAL_MARGIN;
        Size::new(p.anchor.width(), height.max(0.0))
    }
}

#[derive(Clone, Default)]
struct Container {
    color: Option<Val<Color>>,
    elevation: Option<f32>,
    border: Option<(f32, Val<Color>)>,
}

impl Container {
    fn surface(self, color: Color) -> Surface {
        let surface = Surface::new()
            .color(self.color.unwrap_or_else(|| color.into()))
            .elevation(self.elevation.unwrap_or(menu::CONTAINER_ELEVATION));
        match self.border {
            Some((width, color)) => surface.border(width, color),
            None => surface,
        }
    }
}

macro_rules! container {
    () => {
        /// Sets the color of the container. By default it follows from the theme.
        pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
            self.container.color = Some(color.into());
            self
        }

        /// Sets the height of the shadow in dp. The default is 3.
        pub fn elevation(mut self, elevation: f32) -> Self {
            self.container.elevation = Some(elevation);
            self
        }

        /// Adds a border with a width in dp and a color.
        pub fn border(mut self, width: f32, color: impl Into<Val<Color>>) -> Self {
            self.container.border = Some((width, color.into()));
            self
        }
    };
}

/// A list of actions or options that opens on top of the content.
///
/// It opens next to the element that contains it. The arrow keys, and the first letters of the
/// items, move the focus.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| false);
/// Stack::new().show(ui, |ui| {
///     Button::tonal("Edit").on_click(move || is_open.set(true)).show(ui);
///     Menu::new(is_open.get()).on_dismiss(move || is_open.set(false)).show(ui, |ui| {
///         MenuItem::new("Undo").shortcut("Ctrl+Z").on_click(|| println!("undo")).show(ui);
///         MenuItem::new("Redo").shortcut("Ctrl+Y").on_click(|| println!("redo")).show(ui);
///     });
/// });
/// # }
/// ```
#[doc(alias = "DropdownMenu")]
#[doc(alias = "DropdownMenuPopup")]
#[derive(Clone)]
#[must_use = "call `show` to add the menu"]
pub struct Menu {
    open: bool,
    grouped: bool,
    vibrant: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    position: MenuPosition,
    offset: Point,
    margin: Point,
    scroll: Option<ScrollState>,
    label: Option<Rc<str>>,
    modifier: Modifier,
    container: Container,
    shape: Option<Shape>,
    field: Option<FieldMenu>,
}

impl Menu {
    /// Creates a menu that is open or closed.
    pub fn new(open: bool) -> Self {
        Self {
            open,
            grouped: false,
            vibrant: false,
            on_dismiss: None,
            position: MenuPosition::default(),
            offset: Point::ZERO,
            margin: Point::new(0.0, VERTICAL_MARGIN),
            scroll: None,
            label: None,
            modifier: Modifier::new(),
            container: Container::default(),
            shape: None,
            field: None,
        }
    }

    pub(crate) fn of_field(open: bool, overhang: f32, modal: bool) -> Self {
        Self { field: Some(FieldMenu { overhang, modal }), margin: Point::ZERO, ..Self::new(open) }
    }

    /// Creates a menu that is open or closed and consists of [`MenuGroup`]s.
    ///
    /// Every group has its own container, so the color, the elevation, the border and the shape of
    /// the menu have no effect.
    pub fn grouped(open: bool) -> Self {
        let margin = Point::new(HORIZONTAL_MARGIN, VERTICAL_MARGIN);
        Self { grouped: true, margin, ..Self::new(open) }
    }

    setters!(modifier label);
    container!();

    /// Calls `f` when the menu should close: after a click on an item or outside, or when the user
    /// goes back.
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    /// Sets the side at which the menu opens. The default is [`MenuPosition::Below`].
    pub fn position(mut self, position: MenuPosition) -> Self {
        self.position = position;
        self
    }

    /// Moves the menu by a distance in dp. A positive `x` moves it in the direction of reading.
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = Point::new(x, y);
        self
    }

    /// Uses more colorful groups and items.
    pub fn vibrant(mut self) -> Self {
        self.vibrant = true;
        self
    }

    /// Sets the state that scrolls a menu that is higher than the window.
    pub fn scroll(mut self, state: ScrollState) -> Self {
        self.scroll = Some(state);
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Adds the menu to the interface. `content` adds the items, and runs only while the menu is
    /// visible.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let motion = ui.theme().motion;
        ui.presence(self.open, motion.fast_spatial, motion.fast_spatial, |ui, progress| {
            let open = self.open;
            let opacity = ui.anim(progress.peek());
            ui.effect(open, move || opacity.animate_to(open as u8 as f32, motion.fast_effects));
            self.build(ui, progress.into(), opacity.into(), content);
        });
    }

    fn build(
        self,
        ui: &mut Ui<'_>,
        progress: Val<f32>,
        opacity: Val<f32>,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        let theme = ui.theme();
        let on_dismiss = ui.remember(|| None::<Rc<dyn Fn()>>);
        on_dismiss.update(|f| f.clone_from(&self.on_dismiss));
        let scroll = self.scroll.unwrap_or_else(|| ui.scroll_state());
        let view = ui.remember(|| Rect::ZERO);
        let scope = MenuScope {
            on_dismiss,
            outer: ui.local::<MenuScope>(),
            vibrant: self.vibrant,
            modal: self.field.is_none_or(|field| field.modal),
            groups: Siblings(ui.remember(Vec::new)),
            scroll,
            view,
        };

        let grows_from = ui.remember(|| Point::ZERO);
        let is_tall = ui.remember(|| false);
        let (position, offset, margin, field) =
            (self.position, self.offset, self.margin, self.field);
        let popup = Popup::new(move |p| {
            let mut p = *p;
            p.anchor.y0 -= field.map_or(0.0, |field| field.overhang);
            let at = position.place(&p, offset, margin);
            grows_from.set(origin(p.anchor, Rect::from_origin_size(at, p.size)));
            is_tall.set(is_tall.peek() || p.size.height >= p.area.height());
            at
        });
        let popup = match field {
            Some(field) if field.modal => popup.max_size(move |p| field.max_size(p)).modal(),
            Some(field) => popup.max_size(move |p| field.max_size(p)).spares_anchor(),
            None => popup.modal(),
        };
        let popup = popup.inert(!self.open).on_dismiss(move || {
            if let Some(on_dismiss) = on_dismiss.peek() {
                on_dismiss();
            }
        });

        let layer = Val::new(move || {
            let scale = CLOSED_SCALE + (1.0 - CLOSED_SCALE) * progress.get();
            Layer { alpha: opacity.get(), origin: grows_from.get(), ..Layer::scale(scale) }
        });
        let mut semantics = Semantics::role(Role::Menu);
        semantics.label = self.label;
        let modifier = Modifier::new().layer(layer).on_key(navigate);
        let scrolls = Modifier::new().on_placed(move |bounds| view.set(bounds));
        let scrolls = scrolls.vertical_scroll(scroll);
        let (modifier, color, column) = if self.grouped {
            let column = Column::new().modifier(self.modifier.intrinsic_width());
            let is_tall = is_tall.get();
            let column = column.modifier(if is_tall { scrolls } else { Modifier::new() });
            let column = column.spaced(segmented_menu::SEGMENTED_GAP);
            (modifier.semantics(semantics), ui.content_color(), column)
        } else {
            let (shape, color) = match field {
                None => (menu::CONTAINER_SHAPE, menu::CONTAINER_COLOR),
                Some(_) => (segmented_menu::CONTAINER_SHAPE, standard_menu::CONTAINER_COLOR),
            };
            let shape = self.shape.unwrap_or_else(|| theme.corners(shape).into());
            let surface = self.container.surface(theme.color(color));
            let surface = surface.modifier(modifier).shape(shape).semantics(semantics);
            let (modifier, color) = surface.decorate(ui);
            let inner = self.modifier.padding_xy(0.0, VERTICAL_PADDING);
            let inner = match field {
                None => inner.intrinsic_width(),
                Some(_) => inner.fill_width(),
            };
            (modifier, color, Column::new().modifier(inner.then(scrolls)))
        };
        let items = field.map(|_| GroupScope(Siblings(ui.remember(Vec::new))));
        popup.show(ui, modifier, |ui| {
            ui.provide(scope, |ui| {
                ui.with_color(color, |ui| {
                    column.show(ui, |ui| match items {
                        None => content(ui),
                        Some(items) => ui.provide(items, content),
                    });
                });
            });
        });
    }
}

fn navigate(event: &KeyEvent) -> bool {
    let m = event.modifiers;
    if !event.pressed || m.ctrl || m.alt || m.meta {
        return false;
    }
    let to = match event.key {
        Key::Down => FocusMove::Next,
        Key::Up => FocusMove::Previous,
        Key::Home => FocusMove::First,
        Key::End => FocusMove::Last,
        Key::Char(key) => {
            let typed = event.text.as_ref().and_then(|text| text.chars().next());
            FocusMove::Letter(typed.unwrap_or(key))
        }
        _ => return false,
    };
    move_focus(to);
    true
}

/// The shapes of a [`MenuGroup`] in its states. The group morphs from one to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuGroupShapes {
    /// The usual shape.
    pub rest: Corners,
    /// The shape after the mouse has left the group.
    pub inactive: Corners,
}

/// A group of items in a [`Menu::grouped`], with its own container.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (is_open, by_name) = (ui.remember(|| true), ui.remember(|| true));
/// Menu::grouped(is_open.get()).on_dismiss(move || is_open.set(false)).show(ui, |ui| {
///     MenuGroup::new().label("Sort by").show(ui, |ui| {
///         let item = MenuItem::new("Name").selected(by_name.get());
///         item.on_click(move || by_name.set(true)).show(ui);
///         let item = MenuItem::new("Date").selected(!by_name.get());
///         item.on_click(move || by_name.set(false)).show(ui);
///     });
/// });
/// # }
/// ```
#[doc(alias = "DropdownMenuGroup")]
#[derive(Clone)]
#[must_use = "call `show` to add the group"]
pub struct MenuGroup {
    label: Option<Rc<str>>,
    modifier: Modifier,
    container: Container,
    shapes: Option<MenuGroupShapes>,
    padding: Insets,
}

impl Default for MenuGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuGroup {
    /// The space around a [`Divider`](crate::Divider) between items: 12 dp at the sides, 2 dp above
    /// and below.
    pub const DIVIDER_PADDING: Insets = Insets::symmetric(12.0, 2.0);

    /// Creates a group without a heading.
    pub fn new() -> Self {
        Self {
            label: None,
            modifier: Modifier::new(),
            container: Container::default(),
            shapes: None,
            padding: Insets::vertical(GROUP_PADDING),
        }
    }

    setters!(modifier);
    container!();

    /// Sets the heading.
    #[doc(alias = "DropdownMenuGroupLabel")]
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the shapes of the states. By default they follow from the theme and the position in the
    /// menu.
    pub fn shapes(mut self, shapes: MenuGroupShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    /// Sets the space around the content. The default is 2 dp above and below.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Adds the group to the interface. `content` adds the items.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let theme = ui.theme();
            let interaction = ui.interaction();
            let menu = ui.local::<MenuScope>();
            let groups = menu.as_ref().map(|menu| menu.groups);
            let place = match groups {
                Some(groups) => groups.join(ui, interaction),
                None => Modifier::new(),
            };

            let withdrawal = ui.anim(0.0);
            let was_hovered = ui.remember(|| false);
            let motion = theme.motion.fast_spatial;
            ui.watch(move || {
                let hovered = interaction.is_hovered();
                let inactive = was_hovered.peek() && !hovered;
                was_hovered.set(was_hovered.peek() || hovered);
                withdrawal.animate_to(inactive as u8 as f32, motion);
            });
            let outer = theme.corners(segmented_menu::CONTAINER_SHAPE);
            let inner = theme.corners(segmented_menu::GROUP_SHAPE);
            let inactive = theme.corners(segmented_menu::INACTIVE_CONTAINER_SHAPE);
            let shapes = self.shapes;
            let shape = Val::new(move || {
                let shapes = shapes.unwrap_or_else(|| {
                    let ends = groups.map_or((true, true), |groups| groups.ends(interaction));
                    MenuGroupShapes { rest: round_ends(ends, outer, inner), inactive }
                });
                Shape::Corners(shapes.rest.lerp(shapes.inactive, withdrawal.get()))
            });

            let vibrant = menu.is_some_and(|menu| menu.vibrant);
            let color = theme.color(if vibrant {
                vibrant_menu::CONTAINER_COLOR
            } else {
                standard_menu::CONTAINER_COLOR
            });
            let surface = self.container.surface(color).shape(shape);
            let (modifier, color) = surface.modifier(place.hoverable(interaction)).decorate(ui);
            let modifier = modifier.then(self.modifier).padding(self.padding);
            let items = GroupScope(Siblings(ui.remember(Vec::new)));
            Column::new().modifier(modifier).show(ui, |ui| {
                ui.with_color(color, |ui| {
                    if let Some(label) = self.label {
                        let modifier = Modifier::new()
                            .width_in(MIN_WIDTH, MAX_WIDTH)
                            .min_size(0.0, GROUP_LABEL_HEIGHT)
                            .padding(GROUP_LABEL_PADDING)
                            .wrap_height(Align::CENTER_START);
                        Text::new(label).style(TypeKey::LabelLarge).modifier(modifier).show(ui);
                    }
                    ui.provide(items, content);
                });
            });
        });
    }
}

/// The colors of a [`MenuItem`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuItemColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the label.
    pub label: Color,
    /// The color of the content in front of the label.
    pub icon: Color,
    /// The color of the content behind the label.
    pub trailing: Color,
    /// The color of the container if the item is disabled.
    pub disabled_container: Color,
    /// The color of the label if the item is disabled.
    pub disabled_label: Color,
    /// The color of the content in front of the label if the item is disabled.
    pub disabled_icon: Color,
    /// The color of the content behind the label if the item is disabled.
    pub disabled_trailing: Color,
    /// The color of the container if the item is on.
    pub selected_container: Color,
    /// The color of the label if the item is on.
    pub selected_label: Color,
    /// The color of the content in front of the label if the item is on.
    pub selected_icon: Color,
    /// The color of the content behind the label if the item is on.
    pub selected_trailing: Color,
}

macro_rules! item_colors {
    ($c:ident, $t:ident) => {
        Self {
            container: Color::TRANSPARENT,
            label: $c.get($t::ITEM_LABEL_TEXT_COLOR),
            icon: $c.get($t::ITEM_LEADING_ICON_COLOR),
            trailing: $c.get($t::ITEM_TRAILING_ICON_COLOR),
            disabled_container: Color::TRANSPARENT,
            disabled_label: $c
                .get($t::ITEM_DISABLED_LABEL_TEXT_COLOR)
                .with_alpha($t::ITEM_DISABLED_LABEL_TEXT_OPACITY),
            disabled_icon: $c
                .get($t::ITEM_DISABLED_LEADING_ICON_COLOR)
                .with_alpha($t::ITEM_DISABLED_LEADING_ICON_OPACITY),
            disabled_trailing: $c
                .get($t::ITEM_DISABLED_TRAILING_ICON_COLOR)
                .with_alpha($t::ITEM_DISABLED_TRAILING_ICON_OPACITY),
            selected_container: $c.get($t::ITEM_SELECTED_CONTAINER_COLOR),
            selected_label: $c.get($t::ITEM_SELECTED_LABEL_TEXT_COLOR),
            selected_icon: $c.get($t::ITEM_SELECTED_LEADING_ICON_COLOR),
            selected_trailing: $c.get($t::ITEM_SELECTED_TRAILING_ICON_COLOR),
        }
    };
}

impl MenuItemColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn standard(c: &ColorScheme) -> Self {
        item_colors!(c, standard_menu)
    }

    /// Returns the colors of items in a [`Menu::vibrant`].
    pub fn vibrant(c: &ColorScheme) -> Self {
        item_colors!(c, vibrant_menu)
    }

    fn content(&self, enabled: bool, selected: bool) -> [Color; 3] {
        match (enabled, selected) {
            (false, _) => [self.disabled_label, self.disabled_icon, self.disabled_trailing],
            (true, true) => [self.selected_label, self.selected_icon, self.selected_trailing],
            (true, false) => [self.label, self.icon, self.trailing],
        }
    }
}

/// The shapes of a [`MenuItem`] in its states. The item morphs from one to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuItemShapes {
    /// The shape of an item that is not on.
    pub rest: Corners,
    /// The shape of an item that is on.
    pub selected: Corners,
}

struct ItemMetrics {
    height: f32,
    padding: Insets,
    gap: f32,
    leading_icon: f32,
    trailing_icon: f32,
    shortcut_margin: f32,
}

const PLAIN: ItemMetrics = ItemMetrics {
    height: 48.0,
    padding: Insets::horizontal(12.0),
    gap: 12.0,
    leading_icon: list::ITEM_LEADING_ICON_SIZE,
    trailing_icon: list::ITEM_TRAILING_ICON_SIZE,
    shortcut_margin: 0.0,
};

const EXPRESSIVE: ItemMetrics = ItemMetrics {
    height: segmented_menu::ITEM,
    padding: Insets::all(12.0),
    gap: 8.0,
    leading_icon: segmented_menu::ITEM_LEADING_ICON_SIZE,
    trailing_icon: segmented_menu::ITEM_TRAILING_ICON_SIZE,
    shortcut_margin: 0.0,
};

const PRECISE: ItemMetrics = ItemMetrics {
    padding: Insets::new(16.0, 12.0, 10.0, 12.0),
    gap: 12.0,
    trailing_icon: 24.0,
    shortcut_margin: 6.0,
    ..EXPRESSIVE
};

/// An action or an option in a [`Menu`].
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| true);
/// Menu::new(is_open.get()).on_dismiss(move || is_open.set(false)).show(ui, |ui| {
///     MenuItem::new("Copy").icon(icons::CONTENT_COPY).shortcut("Ctrl+C").show(ui);
///     MenuItem::new("Delete")
///         .icon(icons::DELETE)
///         .supporting("Moves to the trash")
///         .on_click(|| println!("deleted"))
///         .show(ui);
/// });
/// # }
/// ```
#[doc(alias = "DropdownMenuItem")]
#[doc(alias = "CheckableDropdownMenuItem")]
#[doc(alias = "SelectableDropdownMenuItem")]
#[must_use = "call `show` to add the item"]
pub struct MenuItem<'a> {
    label: Text,
    supporting: Option<Rc<str>>,
    icon: Option<IconSource>,
    selected_icon: Option<IconSource>,
    leading: Option<Slot<'a>>,
    shortcut: Option<Rc<str>>,
    trailing_icon: Option<IconSource>,
    trailing: Option<Slot<'a>>,
    toggle: Option<Toggling>,
    selected: Option<bool>,
    on_click: Option<Rc<dyn Fn()>>,
    closes: Option<bool>,
    enabled: bool,
    modifier: Modifier,
    interaction: Option<Interaction>,
    colors: Option<MenuItemColors>,
    shapes: Option<MenuItemShapes>,
    padding: Option<Insets>,
}

impl<'a> MenuItem<'a> {
    /// Creates an item with a label.
    pub fn new(label: impl Into<Text>) -> Self {
        Self {
            label: label.into(),
            supporting: None,
            icon: None,
            selected_icon: None,
            leading: None,
            shortcut: None,
            trailing_icon: None,
            trailing: None,
            toggle: None,
            selected: None,
            on_click: None,
            closes: None,
            enabled: true,
            modifier: Modifier::new(),
            interaction: None,
            colors: None,
            shapes: None,
            padding: None,
        }
    }

    setters!(modifier enabled interaction on_click);

    /// Sets the icon in front of the label.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets the icon that an item shows while it is on. It replaces [`icon`](Self::icon).
    pub fn selected_icon(mut self, icon: impl ToIcon) -> Self {
        self.selected_icon = icon.to_icon();
        self
    }

    /// Sets the icon behind the label.
    pub fn trailing_icon(mut self, icon: impl ToIcon) -> Self {
        self.trailing_icon = icon.to_icon();
        self
    }

    /// Sets the text behind the label, usually the keys for the same action.
    #[doc(alias = "DropdownMenuItemTrailingLabel")]
    pub fn shortcut(mut self, shortcut: impl Into<Rc<str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Sets a second line of text below the label.
    pub fn supporting(mut self, text: impl Into<Rc<str>>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    slots! {
        /// Sets the content in front of the label. It follows the [`icon`](Self::icon) if there is
        /// one.
        leading
        /// Sets the content at the end of the item, behind the shortcut and the trailing icon.
        trailing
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
    /// Screen readers announce it like a radio button. An opening menu scrolls to the selected
    /// item. [`toggle`](Self::toggle) takes precedence.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Sets whether a click also closes the menu.
    ///
    /// By default it does, except for items with [`toggle`](Self::toggle) or
    /// [`selected`](Self::selected).
    pub fn closes(mut self, closes: bool) -> Self {
        self.closes = Some(closes);
        self
    }

    /// Sets the colors. By default they follow from the theme and the menu.
    pub fn colors(mut self, colors: MenuItemColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shapes of the states. By default they follow from the theme and the position in the
    /// group.
    ///
    /// They have no effect on plain items, which are rectangular: those outside a group without a
    /// state.
    pub fn shapes(mut self, shapes: MenuItemShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    /// Sets the space around the content.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Adds the item to the interface.
    #[track_caller]
    pub fn show(mut self, ui: &mut Ui<'_>) {
        let (label, supporting) = (self.label.clone(), self.supporting.take());
        let two_lines = supporting.is_some();
        ui.component(|ui| {
            self.build(ui, None, two_lines, |ui| match supporting {
                None => {
                    let modifier = Modifier::new().weight(1.0).wrap_width(Align::CENTER_START);
                    label.modifier(modifier).show(ui);
                }
                Some(supporting) => Column::new().weight(1.0).show(ui, |ui| {
                    label.show(ui);
                    Text::new(supporting).style(segmented_menu::ITEM_SUPPORTING_TEXT_FONT).show(ui);
                }),
            });
        });
    }

    /// Adds the item with your own content instead of the label and the second line.
    ///
    /// The label is then only the name for screen readers.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let name = Some(self.label.text.clone());
        ui.component(|ui| {
            self.build(ui, name, false, |ui| {
                Stack::new().weight(1.0).align(Align::CENTER_START).show(ui, content);
            });
        });
    }

    fn build(
        self,
        ui: &mut Ui<'_>,
        name: Option<Rc<str>>,
        two_lines: bool,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        let theme = ui.theme();
        let (menu, group) = (ui.local::<MenuScope>(), ui.local::<GroupScope>());
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let on = self.toggle.as_ref().map(|toggle| toggle.0).or(self.selected);
        let (enabled, is_on) = (self.enabled, on == Some(true));
        let expressive = group.is_some() || on.is_some();
        let m = match (expressive, theme.precise_pointer) {
            (true, true) => &PRECISE,
            (true, false) => &EXPRESSIVE,
            (false, _) => &PLAIN,
        };

        let colors = self.colors.unwrap_or_else(|| {
            if menu.as_ref().is_some_and(|menu| menu.vibrant) {
                MenuItemColors::vibrant(&theme.colors)
            } else {
                MenuItemColors::standard(&theme.colors)
            }
        });
        let [label_color, icon_color, trailing_color] = colors.content(enabled, is_on);
        let rest = if enabled { colors.container } else { colors.disabled_container };
        let highlight = ui.animate((is_on && enabled) as u8 as f32, theme.motion.fast_effects);
        let container = match on {
            None => rest.into(),
            Some(_) => Val::new(move || match highlight.get() {
                t if rest.a == 0.0 => colors.selected_container.fade(t),
                t => rest.lerp(colors.selected_container, t),
            }),
        };

        let mut place = Modifier::new();
        let mut shape = Val::Const(Shape::RECT);
        if expressive {
            let siblings = group.map(|group| group.0);
            if let Some(siblings) = siblings {
                place = siblings.join(ui, interaction);
            }
            let outer = theme.corners(segmented_menu::ITEM_FIRST_CHILD_SHAPE);
            let inner = theme.corners(segmented_menu::ITEM_SHAPE);
            let selected = theme.corners(segmented_menu::ITEM_SELECTED_SHAPE);
            let shapes = self.shapes;
            let progress = ui.animate(is_on as u8 as f32, theme.motion.fast_spatial);
            shape = Val::new(move || {
                let shapes = shapes.unwrap_or_else(|| {
                    let ends = siblings.map_or((true, true), |siblings| siblings.ends(interaction));
                    let ends = if ends == (true, true) { (false, false) } else { ends };
                    MenuItemShapes { rest: round_ends(ends, outer, inner), selected }
                });
                Shape::Corners(shapes.rest.lerp(shapes.selected, progress.get()))
            });
        }

        let is_start = ui.remember(|| self.selected == Some(true));
        if let Some(menu) = menu.clone().filter(|_| is_start.peek()) {
            place = place.on_placed(move |bounds| {
                if is_start.peek() {
                    is_start.set(false);
                    menu.start_at(interaction, bounds);
                }
            });
        }

        let mut semantics = match (&self.toggle, self.selected) {
            (Some(_), _) => Semantics::role(Role::Checkbox).toggled(is_on),
            (None, Some(_)) => Semantics::role(Role::RadioButton).selected(is_on),
            (None, None) => Semantics::role(Role::MenuItem),
        };
        semantics.label = name;
        let menu = menu.filter(|_| self.closes.unwrap_or(on.is_none()));
        let on_click = toggling_click(self.toggle, self.on_click);
        let space = match (expressive, two_lines) {
            (true, true) => Insets::symmetric(4.0, 2.0),
            (true, false) => Insets::horizontal(4.0),
            _ => Insets::ZERO,
        };
        let surface = Surface::new()
            .modifier(place.then(self.modifier).fill_width().padding(space))
            .color(container)
            .content_color(label_color)
            .shape(shape)
            .enabled(enabled)
            .interaction(interaction)
            .semantics(semantics)
            .on_click(move || {
                on_click.iter().for_each(|f| f());
                menu.iter().for_each(|menu| menu.finish());
            });
        let (modifier, _) = surface.decorate(ui);
        let modifier = modifier
            .width_in(MIN_WIDTH, MAX_WIDTH)
            .min_size(0.0, m.height)
            .padding(self.padding.unwrap_or(m.padding));

        let style = theme.style(TypeKey::LabelLarge);
        let part = |color: Color, icon_size: f32| Content {
            color: color.into(),
            style: style.clone(),
            icon_size,
        };
        Row::new().modifier(modifier).spaced(m.gap).show(ui, |ui| {
            ui.provide(part(icon_color, m.leading_icon), |ui| {
                match (self.icon, self.selected_icon) {
                    (None, Some(icon)) => unfolding_icon(ui, icon, is_on),
                    (icon, selected) => ui.icon(selected.filter(|_| is_on).or(icon)),
                }
                self.leading.into_iter().for_each(|leading| leading(ui));
            });
            ui.provide(part(label_color, m.leading_icon), content);
            ui.provide(part(trailing_color, m.trailing_icon), |ui| {
                if let Some(shortcut) = self.shortcut {
                    let margin = Insets { end: m.shortcut_margin, ..Insets::ZERO };
                    let modifier = Modifier::new().min_size(m.trailing_icon, 0.0).padding(margin);
                    Text::new(shortcut).modifier(modifier).show(ui);
                }
                ui.icon(self.trailing_icon);
                self.trailing.into_iter().for_each(|trailing| trailing(ui));
            });
        });
    }
}

fn unfolding_icon(ui: &mut Ui<'_>, icon: IconSource, visible: bool) {
    let motion = ui.theme().motion;
    let side = ui.icon_size();
    let target = visible as u8 as f32;
    let width = ui.animate(target, motion.fast_spatial);
    let alpha = ui.animate(target, motion.fast_effects);
    let size = Val::new(move || Size::new(side * width.get().max(0.0), side));
    let modifier = Modifier::new()
        .size_of(size)
        .clip(Shape::RECT)
        .alpha(alpha)
        .wrap_unbounded(Align::CENTER_END);
    Icon::new(icon).modifier(modifier).show(ui);
}
