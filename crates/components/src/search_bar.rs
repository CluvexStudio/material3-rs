use std::rc::Rc;

use material3_icons::{ARROW_BACK, SEARCH};
use material3_tokens::{app_bar, motion, search_bar, search_view};
use material3_ui::{
    Align, Anim, Axis, BackGesture, Color, Column, Constraints, Cross, Easing, EnterKey, Insets,
    Interaction, Key, KeyEvent, Layer, Measure, MeasureCx, Modifier, Motion, Point, Popup, Rect,
    Role, Row, Semantics, Shape, Size, State, TextState, Ui, Val, clear_focus,
};

use crate::Label;
use crate::bar_scroll::BarScroll;
use crate::color::ColorScheme;
use crate::divider::Divider;
use crate::icon::{Icon, IconSource, ToIcon};
use crate::icon_button::IconButton;
use crate::ripple::focus_ring;
use crate::scaffold::dock;
use crate::scrim::Scrim;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::text_field::{FieldColor, Opener, TextField, TextFieldColors};
use crate::theme::Material;

const MIN_WIDTH: f32 = 360.0;
const MAX_WIDTH: f32 = 720.0;
const ICON_INSET: f32 = 4.0;

const COMPACT: Size = Size::new(600.0, 480.0);

const DOCKED_MIN_HEIGHT: f32 = 240.0;
const DOCKED_MAX_HEIGHT: [f32; 2] = [2.0 / 3.0, 1.0 / 2.0];

const DIVIDED_PADDING: Insets = Insets::new(0.0, 8.0, 0.0, 8.0);
const CONTAINED_PADDING: Insets = Insets::new(8.0, 4.0, 8.0, 8.0);

const CLOSED: f32 = 0.02;
const FADE_IN: Motion = Motion::tween(
    motion::DURATION_SHORT2 / 1000.0,
    Easing::Cubic(motion::EASING_STANDARD_ACCELERATE_CUBIC_BEZIER),
)
.delayed(motion::DURATION_SHORT1 / 1000.0);
const FADE_OUT: Motion = Motion::tween(
    motion::DURATION_SHORT2 / 1000.0,
    Easing::Cubic(motion::EASING_STANDARD_DECELERATE_CUBIC_BEZIER),
);

const BACK_EASING: Easing = Easing::Cubic([0.1, 0.1, 0.0, 1.0]);
const BACK_SCALE: f32 = 0.9;
const BACK_MARGIN: f32 = 8.0;
const BACK_MAX_Y: f32 = 24.0;

/// The colors of a [`SearchBar`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchBarColors {
    /// The color of the bar, and of the results if they are docked or divided from the bar by a
    /// line.
    pub container: Color,
    /// The color behind the bar and the results if they fill the window without a dividing line.
    pub background: Color,
    /// The color of the line between the bar and the results. See [`SearchBar::divided`].
    pub divider: Color,
    /// The colors of the text field.
    pub field: TextFieldColors,
}

impl SearchBarColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        let field = TextFieldColors::filled(c);
        let with = |key, disabled: FieldColor| FieldColor {
            disabled: disabled.disabled,
            ..c.get(key).into()
        };
        Self {
            container: c.get(search_bar::CONTAINER_COLOR),
            background: c.get(search_view::CONTAINED_BACKGROUND_COLOR),
            divider: c.get(search_view::DIVIDER_COLOR),
            field: TextFieldColors {
                container: Color::TRANSPARENT.into(),
                line: Color::TRANSPARENT.into(),
                text: with(search_bar::INPUT_TEXT_COLOR, field.text),
                placeholder: with(search_bar::SUPPORTING_TEXT_COLOR, field.placeholder),
                leading: with(search_bar::LEADING_ICON_COLOR, field.leading),
                trailing: with(search_bar::TRAILING_ICON_COLOR, field.trailing),
                ..field
            },
        }
    }
}

type Part<'a> = Rc<dyn Fn(&mut Ui<'_>) + 'a>;

/// A bar for a search text that opens a view with results.
///
/// The bar opens when it is clicked or the user types. In windows narrower than 600 dp or lower
/// than 480 dp the results fill the window, in others they appear docked below the bar.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (text, is_open) = (ui.text_state(""), ui.remember(|| false));
/// SearchBar::new(text, is_open).placeholder("Search cities").show(ui, move |ui| {
///     for city in ["Berlin", "Lisbon", "Oslo"] {
///         if text.with(|text| city.contains(text)) {
///             ui.key(city, |ui| ListItem::new(city).show(ui));
///         }
///     }
/// });
/// # }
/// ```
#[doc(alias = "ExpandedFullScreenSearchBar")]
#[doc(alias = "ExpandedFullScreenContainedSearchBar")]
#[doc(alias = "ExpandedDockedSearchBar")]
#[doc(alias = "ExpandedDockedSearchBarWithGap")]
#[doc(alias = "SearchView")]
#[must_use = "call `show` to add the search bar"]
pub struct SearchBar<'a> {
    text: TextState,
    open: State<bool>,
    full_screen: Option<bool>,
    divided: bool,
    placeholder: Option<Rc<str>>,
    leading_icon: Option<IconSource>,
    leading: Option<Part<'a>>,
    trailing: Option<Part<'a>>,
    field: Option<Box<dyn Fn(TextField<'a>) -> TextField<'a> + 'a>>,
    on_search: Option<Rc<dyn Fn(&str)>>,
    enabled: bool,
    elevation: f32,
    shape: Option<Shape>,
    docked_shape: Option<Shape>,
    colors: Option<SearchBarColors>,
    modifier: Modifier,
}

impl<'a> SearchBar<'a> {
    /// Creates a search bar with the state of its text and whether the results are open.
    ///
    /// The bar sets `open` itself. Set it to `false` to close the results, for example after a
    /// choice.
    pub fn new(text: TextState, open: State<bool>) -> Self {
        Self {
            text,
            open,
            full_screen: None,
            divided: false,
            placeholder: None,
            leading_icon: SEARCH.to_icon(),
            leading: None,
            trailing: None,
            field: None,
            on_search: None,
            enabled: true,
            elevation: 0.0,
            shape: None,
            docked_shape: None,
            colors: None,
            modifier: Modifier::new(),
        }
    }

    setters!(modifier enabled);

    /// Makes the results fill the window, whatever its size is.
    pub fn full_screen(mut self) -> Self {
        self.full_screen = Some(true);
        self
    }

    /// Shows the results below the bar, whatever the size of the window is.
    #[doc(alias = "DockedSearchBar")]
    pub fn docked(mut self) -> Self {
        self.full_screen = Some(false);
        self
    }

    /// Shows the bar and the results in one container with a line between them.
    ///
    /// By default they are separate containers.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
    }

    /// Sets the text that an empty bar shows. The default is the word for "Search" in the current
    /// language.
    pub fn placeholder(mut self, placeholder: impl Into<Rc<str>>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the icon in front of the text. The default is a magnifying glass.
    ///
    /// While the results are open, a button to go back takes its place.
    pub fn leading_icon(mut self, icon: impl ToIcon) -> Self {
        self.leading_icon = icon.to_icon();
        self
    }

    /// Sets the content in front of the text, also while the results are open.
    ///
    /// It takes precedence over [`leading_icon`](Self::leading_icon).
    pub fn leading(mut self, content: impl Fn(&mut Ui<'_>) + 'a) -> Self {
        self.leading = Some(Rc::new(content));
        self
    }

    /// Sets the content behind the text.
    pub fn trailing(mut self, content: impl Fn(&mut Ui<'_>) + 'a) -> Self {
        self.trailing = Some(Rc::new(content));
        self
    }

    /// Changes the text field, for options that the search bar does not have itself.
    ///
    /// `f` runs for the field of the bar and for the one above the results.
    pub fn field(mut self, f: impl Fn(TextField<'a>) -> TextField<'a> + 'a) -> Self {
        self.field = Some(Box::new(f));
        self
    }

    /// Calls `f` with the text when the enter key is pressed.
    pub fn on_search(mut self, f: impl Fn(&str) + 'static) -> Self {
        self.on_search = Some(Rc::new(f));
        self
    }

    /// Sets the height of the shadow in dp. The default is 0 dp.
    pub fn elevation(mut self, elevation: f32) -> Self {
        self.elevation = elevation;
        self
    }

    /// Sets the shape of the bar. By default its ends are round.
    pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the shape of docked results. By default it follows from the theme.
    pub fn docked_shape(mut self, shape: impl Into<Shape>) -> Self {
        self.docked_shape = Some(shape.into());
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: SearchBarColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the search bar to the interface. `results` is the content of the view that it opens.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, results: impl FnOnce(&mut Ui<'_>) + 'a) {
        ui.component(|ui| self.build(ui, None, results));
    }

    fn build(
        mut self,
        ui: &mut Ui<'_>,
        color: Option<Val<Color>>,
        results: impl FnOnce(&mut Ui<'_>) + 'a,
    ) {
        let theme = ui.theme();
        let colors = self.colors.unwrap_or_else(|| SearchBarColors::new(&theme.colors));
        let color = color.unwrap_or_else(|| colors.container.into());
        let window = ui.window_size();
        let is_small = window.width < COMPACT.width || window.height < COMPACT.height;
        let full_screen = self.full_screen.unwrap_or(is_small);

        let (open, is_open) = (self.open, self.open.get());
        let motion = &theme.motion;
        let (opening, closing) = match (self.divided, full_screen) {
            (false, true) => (motion.fast_spatial, motion.fast_spatial),
            (false, false) => (motion.default_spatial, motion.fast_spatial),
            (true, _) => (motion.slow_spatial, motion.default_spatial),
        };
        let target = is_open as u8 as f32;
        let progress = ui.animate(target, if is_open { opening } else { closing });
        let fade = ui.animate(target, if is_open { FADE_IN } else { FADE_OUT });
        let is_shown = ui.derive(move || open.get() || progress.get() > CLOSED);

        let bar = ui.interaction();
        ui.watch(move || {
            let is_kept = bar.is_focus_visible() || bar.is_pressed() || open.get();
            if bar.is_focused() && !is_kept {
                clear_focus();
            }
        });
        let opens = move |event: &KeyEvent| {
            let opens = event.pressed && event.key == Key::Down && bar.is_focused();
            if opens {
                open.set(true);
            }
            opens
        };

        let icon = self.leading_icon.clone();
        let icon = icon.map(|icon| -> Part<'a> { Rc::new(move |ui| ui.icon(icon.clone())) });
        let mut field = self.text_field(ui, bar, &colors, icon);
        let revise = field.revise.take();
        let mut field = field.revise(move |edit| {
            revise.iter().for_each(|revise| revise(edit));
            open.set(true);
        });
        let bounds = ui.remember(|| Rect::ZERO);
        let modifier = std::mem::take(&mut self.modifier)
            .width_in(MIN_WIDTH, MAX_WIDTH)
            .alpha(Val::new(move || !is_shown.get() as u8 as f32))
            .on_key(opens);
        let modifier = self.surface(ui, modifier, bar, color.clone(), self.elevation.into());
        let modifier = modifier.on_placed(move |at| bounds.set(at));

        let is_shown = is_shown.get();
        let page = Opening { full_screen, colors, color, progress, fade, bounds };
        let menu = move |ui: &mut Ui<'_>, _| {
            if is_shown {
                self.page(ui, page, results);
            }
        };
        let toggle = Rc::new(move || open.set(true));
        field.opener = Some(Opener { open, toggle, menu: Box::new(menu) });
        field.modifier(modifier).build(ui);
    }

    fn text_field(
        &self,
        ui: &mut Ui<'_>,
        interaction: Interaction,
        colors: &SearchBarColors,
        icon: Option<Part<'a>>,
    ) -> TextField<'a> {
        let inset = |by: f32, content: Part<'a>| {
            move |ui: &mut Ui<'_>| {
                ui.stack(Modifier::new().offset(Point::new(by, 0.0)), |ui| content(ui));
            }
        };
        let text = self.text;
        let placeholder = self.placeholder.clone();
        let mut field = TextField::filled(text)
            .single_line()
            .enter_key(EnterKey::Search)
            .placeholder(placeholder.unwrap_or_else(|| ui.label(Label::SearchBarSearch).into()))
            .colors(colors.field)
            .enabled(self.enabled);
        if let Some(leading) = self.leading.clone().or(icon) {
            field = field.leading(inset(ICON_INSET, leading));
        }
        if let Some(trailing) = self.trailing.clone() {
            field = field.trailing(inset(-ICON_INSET, trailing));
        }
        if let Some(on_search) = self.on_search.clone() {
            field = field.on_submit(move || on_search(&text.text()));
        }
        if let Some(change) = &self.field {
            field = change(field);
        }
        field.interaction(interaction)
    }

    fn surface(
        &self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        interaction: Interaction,
        color: Val<Color>,
        elevation: Val<f32>,
    ) -> Modifier {
        let shape: Val<Shape> = self.shape.clone().unwrap_or(Shape::PILL).into();
        let theme = ui.theme();
        let modifier = focus_ring(modifier, ui, &theme, interaction, &shape);
        let surface = Surface::new().modifier(modifier).color(color).shape(shape);
        surface.elevation(elevation).decorate(ui).0
    }

    fn page(self, ui: &mut Ui<'_>, opening: Opening, results: impl FnOnce(&mut Ui<'_>)) {
        let (open, is_open) = (self.open, self.open.get());
        Popup::window().inert(!is_open).show(ui, Modifier::new(), |ui| {
            let Opening { full_screen, colors, color, progress, fade, bounds } = opening;
            let (contained, elevation) = (!self.divided, self.elevation);
            let safe = ui.safe_area();

            let hide = move || open.set(false);
            let gesture = ui.on_back(is_open, hide);
            let back = ui.remember(|| 0.0);
            ui.watch(move || {
                if open.get() {
                    back.set(gesture.progress());
                }
            });
            let (left, right) =
                if ui.is_rtl() { (safe.end, safe.start) } else { (safe.start, safe.end) };
            let transition = Transition {
                window: ui.window_size(),
                covered: [left, safe.top, right, safe.bottom],
                full_screen,
                contained,
                open,
                progress,
                bounds,
                start: ui.remember(|| bounds.peek()).peek(),
                gesture,
                back,
            };
            let progressed = move || transition.progress();

            let container =
                Val::new(move || color.get().lerp(colors.container, transition.progress()));
            let (color, shape) = if full_screen {
                let background = Val::new(move || colors.background.fade(progressed()));
                let color = if contained { background } else { container.clone() };
                (color, transition.shape(self.shape.clone()))
            } else {
                let key = match contained {
                    true => search_view::CONTAINED_DOCKED_RESULTS_SHAPE,
                    false => search_view::DOCKED_CONTAINER_SHAPE,
                };
                let shape = self.docked_shape.clone();
                let shape = shape.unwrap_or_else(|| ui.theme().corners(key).into());
                (container.clone(), shape.into())
            };
            let (surface, content_color) =
                Surface::new().color(color).shape(shape).elevation(elevation).decorate(ui);
            let has_gap = contained && !full_screen;
            let nothing = Modifier::new();
            let (page, below) = if has_gap { (nothing, surface) } else { (surface, nothing) };

            let input = ui.interaction();
            ui.effect(is_open, move || {
                if is_open {
                    input.request_focus();
                }
            });
            let icon = self.leading_icon.clone();
            let icon = icon.map(|icon| -> Part<'a> {
                Rc::new(move |ui| back_button(ui, icon.clone(), transition, hide))
            });
            let field = self.text_field(ui, input, &colors, icon);
            let color = if contained { container } else { Color::TRANSPARENT.into() };
            let elevation = if contained { elevation } else { 0.0 };
            let bar = self.surface(ui, Modifier::new(), input, color, elevation.into());

            let mut semantics = Semantics::role(Role::Dialog);
            semantics.label = field.name();
            let content = Modifier::new().fill_width();
            let content = match (full_screen, contained) {
                (true, _) => {
                    let alpha = if contained { fade.into() } else { Val::new(progressed) };
                    content.alpha(alpha).padding(Insets { top: 0.0, ..safe })
                }
                (false, true) => {
                    let size = ui.remember(|| Size::ZERO);
                    let slide = move || {
                        let y = (progress.get() - 1.0) * size.get().height / 2.0;
                        Layer { translation: Point::new(0.0, y), ..Layer::alpha(fade.get()) }
                    };
                    content.size_into(size).layer(Val::new(slide))
                }
                (false, false) => content,
            };

            ui.layout(Modifier::new(), PagePlace(transition), |ui| {
                if !full_screen {
                    let shade: Val<f32> = if contained { progress.into() } else { 0.0.into() };
                    let label = ui.label(Label::SnackbarDismiss);
                    Scrim::new(shade).on_click(label, hide).show(ui);
                }
                ui.layout(page.semantics(semantics), PageParts(transition), |ui| {
                    field.modifier(bar).show(ui);
                    ui.layout(below, Uncovered(transition), |ui| {
                        Column::new().modifier(content).show(ui, |ui| {
                            if !contained {
                                Divider::horizontal().color(colors.divider).show(ui);
                            }
                            ui.with_color(content_color, |ui| {
                                ui.with_safe_area(Insets::ZERO, results);
                            });
                        });
                    });
                });
            });
        });
    }
}

fn back_button(ui: &mut Ui<'_>, icon: IconSource, page: Transition, hide: impl Fn() + 'static) {
    ui.stack(Modifier::new(), |ui| {
        let leaving = Modifier::new().alpha(Val::new(move || 1.0 - page.progress()));
        Icon::new(icon).modifier(leaving.align(Align::CENTER)).show(ui);
        IconButton::standard(ARROW_BACK, ui.label(Label::Back))
            .on_click(hide)
            .modifier(Modifier::new().alpha(Val::new(move || page.progress())))
            .show(ui);
    });
}

struct Opening {
    full_screen: bool,
    colors: SearchBarColors,
    color: Val<Color>,
    progress: Anim<f32>,
    fade: Anim<f32>,
    bounds: State<Rect>,
}

#[derive(Clone, Copy)]
struct Transition {
    window: Size,
    covered: [f32; 4],
    full_screen: bool,
    contained: bool,
    open: State<bool>,
    progress: Anim<f32>,
    bounds: State<Rect>,
    start: Rect,
    gesture: BackGesture,
    back: State<f32>,
}

struct Frame {
    page: Rect,
    bar: Rect,
    results: f32,
}

impl Transition {
    fn progress(&self) -> f32 {
        self.progress.get().clamp(0.0, 1.0)
    }

    fn back(&self) -> f32 {
        BACK_EASING.apply(self.back.get())
    }

    fn shape(self, closed: Option<Shape>) -> Val<Shape> {
        Val::new(move || match &closed {
            None => {
                let radius = search_bar::CONTAINER_HEIGHT / 2.0;
                Shape::rounded(radius * self.back().max(1.0 - self.progress()))
            }
            Some(shape) if self.progress() < 0.5 => shape.clone(),
            Some(_) => Shape::RECT,
        })
    }

    fn padding(&self) -> Insets {
        if self.contained { CONTAINED_PADDING } else { DIVIDED_PADDING }
    }

    fn gap(&self, cx: &MeasureCx<'_>) -> f32 {
        let gap = if self.contained { search_view::CONTAINED_DOCKED_BAR_RESULTS_GAP } else { 0.0 };
        cx.round(gap)
    }

    fn docked_height(&self) -> f32 {
        let [_, top, _, bottom] = self.covered;
        let part = DOCKED_MAX_HEIGHT[self.contained as usize];
        (self.window.height * part).min(self.window.height - bottom - top)
    }

    fn results_height(&self, cx: &MeasureCx<'_>) -> f32 {
        let bar = self.bounds.get().height();
        let height = if self.full_screen {
            self.window.height - self.covered[1] - bar - self.padding().height()
        } else {
            self.docked_height() - bar - self.gap(cx)
        };
        height.max(0.0)
    }

    fn frame(&self, cx: &MeasureCx<'_>) -> Frame {
        let (progress, back) = (self.progress(), self.back());
        let Size { width, height } = self.window;
        let is_opening = self.open.get() && self.progress.is_running();
        let closed = if is_opening { self.start } else { self.bounds.get() };
        let padding = self.padding();
        let [left, top, right, _] = self.covered;
        let top = top + padding.top;

        let small = Size::new(
            (width * BACK_SCALE).max(closed.width()),
            (height * BACK_SCALE).max(closed.height()),
        );
        let away = width - small.width - BACK_MARGIN;
        let x = if self.gesture.is_from_left() { away } else { BACK_MARGIN };
        let free = ((height - small.height) / 2.0 - BACK_MARGIN).clamp(0.0, BACK_MAX_Y);
        let x = x.max(closed.x1 - small.width).min(closed.x0);
        let y = (top + free * self.gesture.dy() / height).min(closed.y0);
        let open = Rect::from_origin_size(
            Point::new(x, y) * back,
            Size::new(mix(width, small.width, back), mix(height, small.height, back)),
        );

        let page = match self.contained {
            true => open,
            false => Rect::new(
                mix(closed.x0, open.x0, progress),
                mix(closed.y0, open.y0, progress),
                mix(closed.x1, open.x1, progress),
                mix(closed.y1, open.y1, progress),
            ),
        };
        let page =
            Rect::new(cx.round(page.x0), cx.round(page.y0), cx.round(page.x1), cx.round(page.y1));
        let y = mix(closed.y0, open.y0, progress) + top * progress.min(1.0 - back);
        let bar = Rect::new(
            cx.round(mix(closed.x0, page.x0 + left + padding.start, self.progress.get())),
            cx.round(y),
            cx.round(mix(closed.x1, page.x1 - right - padding.end, self.progress.get())),
            cx.round(y) + closed.height(),
        );
        let below = if self.contained { padding.bottom } else { padding.bottom * progress };
        Frame { page, bar, results: bar.y1 + below }
    }
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

struct PagePlace(Transition);

impl Measure for PagePlace {
    fn measure(&self, cx: &mut MeasureCx<'_>, _: Constraints) -> Size {
        let Transition { window, covered, contained, .. } = self.0;
        let page = cx.len() - 1;
        let at = if self.0.full_screen {
            let bounds = self.0.frame(cx).page;
            cx.measure(page, Constraints::fixed(bounds.size()));
            bounds.origin()
        } else {
            cx.measure(0, Constraints::fixed(window));
            cx.place(0, 0.0, 0.0);
            let closed = self.0.bounds.get();
            let progress = self.0.progress.get().max(0.0);
            let most = cx.round(mix(closed.height(), self.0.docked_height(), progress));
            let least = if contained { 0.0 } else { DOCKED_MIN_HEIGHT.min(most) };
            let width = closed.width();
            let size = cx.measure(page, Constraints::new(width, width, least, most));
            Point::new(closed.x0, closed.y0.min(window.height - covered[3] - size.height))
        };
        cx.place(page, at.x, at.y);
        window
    }
}

struct PageParts(Transition);

impl Measure for PageParts {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (bar, top) = if self.0.full_screen {
            let Frame { page, bar, results } = self.0.frame(cx);
            (bar.translate(-page.origin()), results - page.y0)
        } else {
            let bar = self.0.bounds.get().size().to_rect();
            (bar, bar.height() + self.0.gap(cx))
        };
        cx.measure(0, Constraints::fixed(bar.size()));
        cx.place(0, bar.x0, bar.y0);
        let space = Constraints { min_width: c.max_width, min_height: 0.0, ..c };
        let results = cx.measure(1, space.shrink(0.0, top));
        cx.place(1, 0.0, top);
        Size::new(c.max_width, c.constrain_height(top + results.height))
    }
}

struct Uncovered(Transition);

impl Measure for Uncovered {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let height = self.0.results_height(cx);
        let size = cx.measure(0, Constraints { max_height: height, ..c });
        cx.place(0, 0.0, 0.0);
        c.constrain(size)
    }
}

/// The colors of an [`AppBarWithSearch`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppBarWithSearchColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the container while content is behind it.
    pub scrolled_container: Color,
    /// The color of the search bar while content is behind the app bar.
    pub scrolled_search_bar: Color,
    /// The color of the navigation icon.
    pub navigation_icon: Color,
    /// The color of the actions.
    pub actions: Color,
}

impl AppBarWithSearchColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        Self {
            container: c.get(app_bar::CONTAINER_COLOR),
            scrolled_container: c.get(app_bar::ON_SCROLL_CONTAINER_COLOR),
            scrolled_search_bar: c.get(app_bar::SEARCH_ON_SCROLL_CONTAINER_COLOR),
            navigation_icon: c.get(app_bar::LEADING_ICON_COLOR),
            actions: c.get(app_bar::TRAILING_ICON_COLOR),
        }
    }
}

const ICON_PADDING: f32 = 4.0;
const BAR_PADDING: [f32; 2] = [8.0, 4.0];
const ADAPTIVE_WIDTH: f32 = 312.0;
const ADAPTIVE_PART: f32 = 0.5;

/// A bar at the top of a screen with a [`SearchBar`] between a navigation icon and actions.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (text, is_open) = (ui.text_state(""), ui.remember(|| false));
/// AppBarWithSearch::new(SearchBar::new(text, is_open).placeholder("Search mail"))
///     .navigation_icon(|ui| IconButton::standard(icons::MENU, "Menu").show(ui))
///     .actions(|ui| IconButton::standard(icons::PERSON, "Account").show(ui))
///     .show(ui, |ui| ui.text("No recent searches"));
/// # }
/// ```
#[doc(alias = "TopSearchBar")]
#[must_use = "call `show` to add the bar"]
pub struct AppBarWithSearch<'a> {
    search: SearchBar<'a>,
    navigation_icon: Option<Slot<'a>>,
    actions: Option<Slot<'a>>,
    align: Cross,
    adaptive_width: Option<f32>,
    padding: Insets,
    colors: Option<AppBarWithSearchColors>,
    scroll: Option<BarScroll>,
    scrolled: Option<Val<bool>>,
    modifier: Modifier,
}

impl<'a> AppBarWithSearch<'a> {
    /// Creates an app bar around `search`.
    pub fn new(search: SearchBar<'a>) -> Self {
        Self {
            search,
            navigation_icon: None,
            actions: None,
            align: Cross::CENTER,
            adaptive_width: None,
            padding: Insets::ZERO,
            colors: None,
            scroll: None,
            scrolled: None,
            modifier: Modifier::new(),
        }
    }

    setters!(modifier);

    slots! {
        /// Sets the content at the start of the bar, usually an [`IconButton`].
        navigation_icon
        /// Sets the content at the end of the bar, usually several [`IconButton`]s.
        actions
    }

    /// Sets the place of the search bar if there is more space than it needs. The default is
    /// [`Cross::CENTER`].
    pub fn align(mut self, align: Cross) -> Self {
        self.align = align;
        self
    }

    /// Makes the search bar half as wide as the free space, but at least 312 dp and at most `max`
    /// dp.
    #[doc(alias = "SearchBarWidth")]
    pub fn adaptive_width(mut self, max: f32) -> Self {
        self.adaptive_width = Some(max);
        self
    }

    /// Sets additional space around the content. By default there is none but the safe area.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: AppBarWithSearchColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets how the bar reacts when the content of the [`Scaffold`](crate::Scaffold) scrolls.
    #[doc(alias = "SearchBarScrollBehavior")]
    pub fn scroll(mut self, scroll: BarScroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Sets whether content is behind the bar, which changes its colors.
    ///
    /// It takes precedence over what [`scroll`](Self::scroll) reports.
    pub fn scrolled(mut self, scrolled: impl Into<Val<bool>>) -> Self {
        self.scrolled = Some(scrolled.into());
        self
    }

    /// Adds the bar to the interface. `results` is the content of the view that the search bar
    /// opens.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, results: impl FnOnce(&mut Ui<'_>) + 'a) {
        ui.component(|ui| self.build(ui, results));
    }

    fn build(mut self, ui: &mut Ui<'_>, results: impl FnOnce(&mut Ui<'_>) + 'a) {
        let around = Insets { bottom: 0.0, ..ui.safe_area() } + self.padding;
        let height = search_bar::CONTAINER_HEIGHT + 2.0 * BAR_PADDING[1];
        dock(ui, self.scroll, around.height() + height);

        let theme = ui.theme();
        let colors = self.colors.unwrap_or_else(|| AppBarWithSearchColors::new(&theme.colors));
        let is_behind = self.scrolled.unwrap_or_else(|| match self.scroll {
            Some(scroll) => Val::new(move || scroll.is_over_content()),
            None => false.into(),
        });
        let either = |rest: Color, scrolled: Color| {
            is_behind.clone().map(move |is_behind| if is_behind { scrolled } else { rest })
        };
        let search_colors = self.search.colors;
        let bar = search_colors.unwrap_or_else(|| SearchBarColors::new(&theme.colors)).container;
        let bar = either(bar, colors.scrolled_search_bar);

        let (mut modifier, mut part) = (self.modifier, Modifier::new());
        let scroll = self.scroll.filter(|scroll| !scroll.is_pinned());
        if let Some(scroll) = scroll {
            modifier = modifier.inert(scroll.is_gone());
            part = part.draggable(scroll.drag(Axis::Vertical, -1.0));
        }
        if colors.container.a > 0.0 || colors.scrolled_container.a > 0.0 {
            modifier = modifier.then(std::mem::take(&mut part));
            let color = either(colors.container, colors.scrolled_container);
            let color = ui.follow(color, theme.motion.default_effects);
            modifier = Surface::new().modifier(modifier).color(color).decorate(ui).0;
        }
        let modifier = modifier.padding(around).clip(Shape::RECT);
        let row = SearchRow { align: self.align, adaptive_width: self.adaptive_width, scroll };
        ui.layout(modifier, row, |ui| {
            let side = |ui: &mut Ui<'_>, id, padding, color, content: Option<Slot<'_>>| {
                if let Some(content) = content {
                    let modifier = part.clone().padding(padding).layout_id(id);
                    let row = Row::new().modifier(modifier);
                    ui.with_color(color, |ui| row.show(ui, content));
                }
            };
            let start = Insets { start: ICON_PADDING, ..Insets::ZERO };
            side(ui, NAVIGATION_ICON, start, colors.navigation_icon, self.navigation_icon);
            self.search.modifier = part.clone().layout_id(BAR).then(self.search.modifier);
            ui.component(|ui| self.search.build(ui, Some(bar), results));
            let end = Insets { end: ICON_PADDING, ..Insets::ZERO };
            side(ui, ACTIONS, end, colors.actions, self.actions);
        });
    }
}

const NAVIGATION_ICON: u32 = 0;
const BAR: u32 = 1;
const ACTIONS: u32 = 2;

struct SearchRow {
    align: Cross,
    adaptive_width: Option<f32>,
    scroll: Option<BarScroll>,
}

impl Measure for SearchRow {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let [beside, above] = BAR_PADDING.map(|padding| cx.round(padding));
        let mut measure = |id: u32| {
            let child = cx.find(id);
            (child, child.map_or(Size::ZERO, |child| cx.measure(child, c.loose())))
        };
        let icons = [measure(NAVIGATION_ICON), measure(ACTIONS)];
        let [(_, start), (_, end)] = icons;
        let used = start.width + end.width + 2.0 * beside;
        let mut space = c.loose().shrink(used, 0.0);
        if let Some(max) = self.adaptive_width {
            let part = space.max_width * ADAPTIVE_PART;
            let wide = if part.is_finite() { part.max(ADAPTIVE_WIDTH) } else { ADAPTIVE_WIDTH };
            let width = cx.round(wide.min(space.max_width).min(max));
            (space.min_width, space.max_width) = (width, width);
        }
        let bar = cx.find(BAR).unwrap_or_default();
        let size = cx.measure(bar, space);

        let width = if c.max_width.is_finite() { c.max_width } else { used + size.width };
        let whole = (size.height + 2.0 * above).max(start.height).max(end.height);
        let hidden = self.scroll.map_or(0.0, |scroll| scroll.hide(cx, whole));
        let middle = |size: Size| (whole - size.height) / 2.0 - hidden;
        let bias = if let Cross::Bias(bias) = self.align { bias } else { 0.0 };
        let x = start.width + beside + (width - used - size.width) * (1.0 + bias) / 2.0;
        cx.place_start(bar, x, middle(size), width);
        for ((child, size), x) in icons.into_iter().zip([0.0, width - end.width]) {
            if let Some(child) = child {
                cx.place_start(child, x, middle(size), width);
            }
        }
        Size::new(width, whole - hidden)
    }
}
