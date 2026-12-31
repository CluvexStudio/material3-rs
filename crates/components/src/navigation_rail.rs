use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::{
    navigation_rail_baseline_item as baseline, navigation_rail_collapsed as collapsed,
    navigation_rail_expanded as wide,
};
use material3_ui::{
    Arrange, Color, Constraints, Insets, MeasureCx, Modifier, Popup, Rect, Role, Semantics, Shape,
    Size, Ui, Val,
};

use crate::navigation_drawer::{BACK_SHRINK, SHEET, Slide, preview_back};
use crate::navigation_item::{Kind, MIN_SIZE, NavigationLabels, Place, lerp};
use crate::scrim::Scrim;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::theme::Material;

const NARROW_SPACE: f32 = 4.0;
const NARROW_HEADER_SPACE: f32 = 8.0 + 2.0 * NARROW_SPACE;

const HEADER: u32 = 0;

/// A column at the start of a window that switches between destinations.
///
/// It can expand to show the labels beside the icons. It suits windows from 600 dp on.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_wide = ui.remember(|| false);
/// NavigationRail::new()
///     .expanded(is_wide.get())
///     .header(|ui| {
///         IconButton::standard(icons::MENU, "Expand").on_click(move || is_wide.toggle()).show(ui);
///     })
///     .show(ui, |ui| {
///         NavigationItem::new(icons::HOME, "Home").selected(true).show(ui);
///         NavigationItem::new(icons::PERSON, "Profile").show(ui);
///     });
/// # }
/// ```
#[doc(alias = "WideNavigationRail")]
#[doc(alias = "ModalWideNavigationRail")]
#[must_use = "call `show` to add the rail"]
pub struct NavigationRail<'a> {
    narrow: bool,
    expanded: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    hides: bool,
    header: Option<Slot<'a>>,
    arrange: Arrange,
    labels: NavigationLabels,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    shape: Option<Val<Shape>>,
    scrim_color: Option<Color>,
    modifier: Modifier,
}

impl Default for NavigationRail<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> NavigationRail<'a> {
    /// Creates a collapsed rail that is 96 dp wide.
    pub fn new() -> Self {
        Self {
            narrow: false,
            expanded: false,
            on_dismiss: None,
            hides: false,
            header: None,
            arrange: Arrange::START,
            labels: NavigationLabels::Always,
            color: None,
            content_color: None,
            shape: None,
            scrim_color: None,
            modifier: Modifier::new(),
        }
    }

    /// Makes the rail 80 dp wide, as in earlier versions of Material 3.
    ///
    /// A narrow rail cannot expand and ignores [`modal`](Self::modal).
    pub fn narrow(mut self) -> Self {
        self.narrow = true;
        self
    }

    /// Sets whether the rail is expanded, with the labels beside the icons. The default is `false`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Makes the expanded rail appear in front of the screen, with a scrim behind it.
    ///
    /// `on_dismiss` runs when the user closes it with a click on the scrim or the back gesture.
    pub fn modal(mut self, on_dismiss: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(on_dismiss));
        self
    }

    /// Hides a [`modal`](Self::modal) rail completely while it is collapsed. Other rails ignore
    /// this.
    ///
    /// The user can then also close the rail by dragging it.
    #[doc(alias = "hideOnCollapse")]
    pub fn hide_when_collapsed(mut self) -> Self {
        self.hides = true;
        self
    }

    slots! {
        /// Sets the content above the items, for example a button for a menu or a
        /// [`Fab`](crate::Fab).
        header
    }

    /// Sets the vertical place of the items. The default is [`Arrange::START`].
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Sets which items show their label. The default is [`NavigationLabels::Always`].
    ///
    /// With [`NavigationLabels::Selected`], an expanded rail still shows all labels.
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

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the color of the scrim behind a modal rail. By default it follows from the theme.
    pub fn scrim_color(mut self, color: Color) -> Self {
        self.scrim_color = Some(color);
        self
    }

    setters!(modifier);

    /// Adds the rail to the interface. `items` adds every
    /// [`NavigationItem`](crate::NavigationItem).
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, items: impl FnOnce(&mut Ui<'_>)) {
        let items: Slot<'_> = Box::new(items);
        ui.component(|ui| match self.on_dismiss.clone().filter(|_| !self.narrow) {
            None => self.show_in_place(ui, items),
            Some(on_dismiss) if self.hides => self.show_sliding(ui, on_dismiss, items),
            Some(on_dismiss) => self.show_over(ui, on_dismiss, items),
        });
    }

    fn show_in_place(self, ui: &mut Ui<'_>, items: Slot<'_>) {
        let motion = ui.theme().motion.default_spatial;
        let expansion = ui.animate(self.expanded as u8 as f32, motion);
        let kind = if self.narrow { Kind::NarrowRail } else { Kind::Rail(expansion) };
        let rail = self.rail(ui, false, self.modifier.clone());
        rail.show(ui, kind, self.header, Some(items));
    }

    fn show_over(self, ui: &mut Ui<'_>, on_dismiss: Rc<dyn Fn()>, items: Slot<'_>) {
        let theme = ui.theme();
        let (motion, expanded) = (theme.motion.fast_spatial, self.expanded);
        let visibility = ui.animate(expanded as u8 as f32, theme.motion.default_effects);
        let place = ui.remember(|| Rect::ZERO);
        let behind = self.modifier.clone().on_placed(move |rect| place.set(rect));
        let behind = self.rail(ui, false, behind);
        let front = self.rail(ui, true, Modifier::new());
        let (safe_area, window) = (ui.safe_area(), ui.window_size());
        let insets = Val::new(move || {
            let place = place.get();
            let around = if place.is_empty() {
                Insets::ZERO
            } else {
                Insets::new(0.0, place.y0, 0.0, window.height - place.y1)
            };
            around + Insets { end: 0.0, ..safe_area }
        });
        let (mut header, mut items) = (self.header, Some(items));

        ui.presence(expanded, motion, motion, |ui, expansion| {
            Popup::window().inert(!expanded).show(ui, Modifier::new(), |ui| {
                scrim(ui, visibility, self.scrim_color, on_dismiss.clone());
                let (size, rtl) = (ui.remember(|| Size::ZERO), ui.is_rtl());
                let back = ui.on_back(expanded, move || on_dismiss());
                let layer = |i: usize| {
                    let grow = BACK_SHRINK.width;
                    Modifier::new()
                        .layer(Val::new(move || preview_back(back, size.get(), grow, rtl)[i]))
                };
                let front = Rail {
                    outer: Modifier::new().size_into(size).then(layer(0)),
                    inner: layer(1),
                    insets,
                    ..front
                };
                front.show(ui, Kind::Rail(expansion), header.take(), items.take());
            });
        });
        let collapsed = ui.anim(0.0);
        behind.show(ui, Kind::Rail(collapsed), header, items);
    }

    fn show_sliding(self, ui: &mut Ui<'_>, on_dismiss: Rc<dyn Fn()>, items: Slot<'_>) {
        let (expanded, motion) = (self.expanded, ui.theme().motion.default_spatial);
        let slide = Slide::new(ui, expanded, motion, motion);
        if !slide.is_present(ui) {
            return;
        }
        Popup::window().inert(!expanded).show(ui, Modifier::new(), |ui| {
            let [by_drag, by_back] = [on_dismiss.clone(), on_dismiss.clone()];
            let drag = slide.drag(motion, Rc::new(move |_| by_drag()));
            let back = ui.on_back(expanded, move || by_back());
            let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| slide.measure(cx, c);
            ui.layout(Modifier::new().fill().draggable(drag), measure, |ui| {
                scrim(ui, slide.visibility(), self.scrim_color, on_dismiss);
                let [outer, inner] = slide.modifiers(back, BACK_SHRINK.width);
                let outer =
                    Modifier::new().layout_id(SHEET).then(outer).then(self.modifier.clone());
                let rail = Rail { inner, ..self.rail(ui, true, outer) };
                let expansion = ui.anim(1.0);
                rail.show(ui, Kind::Rail(expansion), self.header, Some(items));
            });
        });
    }

    fn rail(&self, ui: &Ui<'_>, modal: bool, outer: Modifier) -> Rail {
        let theme = ui.theme();
        let semantics = Semantics::role(Role::TabList);
        let (color, shape, semantics) = if modal {
            let label = ui.label(Label::WideNavigationRailPaneTitle);
            (wide::MODAL_CONTAINER_COLOR, wide::MODAL_CONTAINER_SHAPE, semantics.label(label))
        } else {
            (collapsed::CONTAINER_COLOR, collapsed::CONTAINER_SHAPE, semantics)
        };
        Rail {
            semantics,
            color: self.color.clone().unwrap_or_else(|| theme.color(color).into()),
            content_color: self.content_color.clone(),
            shape: self.shape.clone().unwrap_or_else(|| theme.corners(shape).into()),
            insets: Insets { end: 0.0, ..ui.safe_area() }.into(),
            arrange: self.arrange,
            labels: self.labels,
            outer,
            inner: Modifier::new(),
        }
    }
}

fn scrim(
    ui: &mut Ui<'_>,
    visibility: impl Into<Val<f32>>,
    color: Option<Color>,
    on_dismiss: Rc<dyn Fn()>,
) {
    Scrim::new(visibility)
        .color(color)
        .on_click(ui.label(Label::WideNavigationRailCloseRail), move || on_dismiss())
        .show(ui);
}

struct Rail {
    semantics: Semantics,
    color: Val<Color>,
    content_color: Option<Val<Color>>,
    shape: Val<Shape>,
    insets: Val<Insets>,
    arrange: Arrange,
    labels: NavigationLabels,
    outer: Modifier,
    inner: Modifier,
}

impl Rail {
    fn show(self, ui: &mut Ui<'_>, kind: Kind, header: Option<Slot<'_>>, items: Option<Slot<'_>>) {
        let mut surface = Surface::new()
            .modifier(self.outer.fill_height())
            .color(self.color)
            .shape(self.shape)
            .semantics(self.semantics);
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        let (modifier, color) = surface.decorate(ui);
        let modifier = modifier
            .then(self.inner)
            .padding(self.insets)
            .width_in(0.0, wide::CONTAINER_WIDTH_MAXIMUM);

        let (place, arrange) = (Place { kind, labels: self.labels }, self.arrange);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| measure(cx, c, kind, arrange);
        ui.layout(modifier, measure, |ui| {
            ui.with_color(color, |ui| {
                ui.with_safe_area(Insets::ZERO, |ui| {
                    if let Some(header) = header {
                        ui.stack(Modifier::new().layout_id(HEADER), header);
                    }
                    if let Some(items) = items {
                        ui.provide(place, items);
                    }
                });
            });
        });
    }
}

fn measure(cx: &mut MeasureCx<'_>, c: Constraints, kind: Kind, arrange: Arrange) -> Size {
    let expansion = if let Kind::Rail(expansion) = kind { Some(expansion.get()) } else { None };
    let (top, header_space, space, item) = match expansion {
        None => (
            NARROW_SPACE,
            NARROW_HEADER_SPACE,
            NARROW_SPACE,
            Size::new(collapsed::NARROW_CONTAINER_WIDTH, baseline::SHORT_CONTAINER_HEIGHT),
        ),
        Some(t) => (
            collapsed::TOP_SPACE,
            baseline::HEADER_SPACE_MINIMUM,
            lerp(collapsed::ITEM_VERTICAL_SPACE, 0.0, t).max(0.0),
            Size::new(MIN_SIZE.width, lerp(baseline::CONTAINER_HEIGHT, MIN_SIZE.height, t)),
        ),
    };

    let header = cx.find(HEADER);
    let header_size = header.map_or(Size::ZERO, |header| cx.measure(header, c.loose()));
    let c_item = Constraints::new(item.width, c.max_width, item.height, f32::INFINITY);
    let items: Vec<(usize, Size)> =
        (0..cx.len()).filter(|i| Some(*i) != header).map(|i| (i, cx.measure(i, c_item))).collect();
    let widest = items.iter().map(|item| item.1.width).fold(header_size.width, f32::max);
    let width = c.constrain_width(match expansion {
        None => widest.max(collapsed::NARROW_CONTAINER_WIDTH),
        Some(t) => {
            let from = collapsed::CONTAINER_WIDTH;
            let most = lerp(from, wide::CONTAINER_WIDTH_MAXIMUM, t);
            widest.min(most).max(lerp(from, wide::CONTAINER_WIDTH_MINIMUM, t))
        }
    });

    let below_header =
        if header_size.height > 0.0 { top + header_size.height + header_space } else { top };
    let used = items.iter().map(|item| item.1.height + space).sum::<f32>() - space;
    let height = if c.max_height.is_finite() { c.max_height } else { below_header + used.max(0.0) };
    let (mut y, between) = if arrange == Arrange::CENTER {
        (((height - used) / 2.0).max(below_header), 0.0)
    } else {
        let (first, between) = arrange.distribute(height - below_header - used, items.len().max(1));
        (below_header + first, between)
    };

    let is_narrow = expansion.is_none();
    let start = |own: Size| if is_narrow { (width - own.width) / 2.0 } else { 0.0 };
    if let Some(header) = header {
        cx.place_start(header, start(header_size), top, width);
    }
    for (i, size) in items {
        cx.place_start(i, start(size), y, width);
        y += size.height + space + between;
    }
    Size::new(width, height)
}
