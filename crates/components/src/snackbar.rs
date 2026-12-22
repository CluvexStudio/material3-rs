use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use material3_icons as icons;
use material3_locale::Label;
use material3_tokens::snackbar;
use material3_ui::{
    Align, Color, Constraints, Insets, Layer, MeasureCx, Modifier, Preferences, Role, Semantics,
    Shape, Size, Stack, State, Ui, Val, sleep, untracked,
};

use crate::button::{Button, ButtonColors, ButtonStyle};
use crate::color::ColorScheme;
use crate::icon_button::IconButton;
use crate::setters::setters;
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;
use crate::tooltip::Tooltip;

const MAX_WIDTH: f32 = 600.0;
const SPACE: f32 = 16.0;
const TEXT_PADDING: f32 = 14.0;
const ACTION_SPACE: f32 = 8.0;
const BELOW_ACTION: f32 = 4.0;
const ACTION_PADDING: Insets = Insets::symmetric(12.0, 8.0);
const MARGIN: f32 = 12.0;
const CLOSED_SCALE: f32 = 0.8;

const TEXT: u32 = 0;
const ACTION: u32 = 1;
const CLOSE: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnackbarDuration {
    Short,
    Long,
    Indefinite,
}

impl SnackbarDuration {
    fn seconds(self) -> Option<f64> {
        match self {
            Self::Short => Some(4.0),
            Self::Long => Some(10.0),
            Self::Indefinite => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnackbarColors {
    pub container: Val<Color>,
    pub content: Val<Color>,
    pub action: Val<Color>,
    pub close_button: Val<Color>,
}

impl SnackbarColors {
    pub fn new(colors: &ColorScheme) -> Self {
        Self {
            container: colors.get(snackbar::CONTAINER_COLOR).into(),
            content: colors.get(snackbar::SUPPORTING_TEXT_COLOR).into(),
            action: colors.get(snackbar::ACTION_LABEL_TEXT_COLOR).into(),
            close_button: colors.get(snackbar::ICON_COLOR).into(),
        }
    }
}

#[derive(Clone)]
#[must_use = "call `show` to add the snackbar, or hand it to `Snackbars::show`"]
pub struct Snackbar {
    message: Text,
    action: Option<(Rc<str>, Rc<dyn Fn()>)>,
    action_below: bool,
    close_button: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    duration: Option<SnackbarDuration>,
    colors: Option<SnackbarColors>,
    shape: Option<Val<Shape>>,
    modifier: Modifier,
}

impl<T: Into<Rc<str>>> From<T> for Snackbar {
    fn from(message: T) -> Self {
        Self::new(message)
    }
}

impl Snackbar {
    pub fn new(message: impl Into<Text>) -> Self {
        Self {
            message: message.into(),
            action: None,
            action_below: false,
            close_button: false,
            on_dismiss: None,
            duration: None,
            colors: None,
            shape: None,
            modifier: Modifier::new(),
        }
    }

    setters!(modifier);

    pub fn action(mut self, label: impl Into<Rc<str>>, f: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    #[doc(alias = "actionOnNewLine")]
    pub fn action_below(mut self) -> Self {
        self.action_below = true;
        self
    }

    #[doc(alias = "withDismissAction")]
    pub fn close_button(mut self) -> Self {
        self.close_button = true;
        self
    }

    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    pub fn duration(mut self, duration: SnackbarDuration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn colors(mut self, colors: SnackbarColors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let message = self.message.clone();
        ui.component(|ui| self.build(ui, None, |ui| message.show(ui)));
    }

    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let message = self.message.text.clone();
        ui.component(|ui| self.build(ui, Some(message), content));
    }

    fn build(self, ui: &mut Ui<'_>, name: Option<Rc<str>>, content: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let colors = self.colors.unwrap_or_else(|| SnackbarColors::new(&theme.colors));
        let shape = self.shape.unwrap_or_else(|| theme.corners(snackbar::CONTAINER_SHAPE).into());
        let mut semantics = Semantics::role(Role::Status);
        semantics.label = name;
        let (modifier, color) = Surface::new()
            .modifier(self.modifier)
            .color(colors.container)
            .content_color(colors.content)
            .shape(shape)
            .elevation(snackbar::CONTAINER_ELEVATION)
            .semantics(semantics)
            .decorate(ui);

        let below = self.action_below && self.action.is_some();
        let part = |id: u32| Modifier::new().layout_id(id);
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| arrange(cx, c, below);
        ui.layout(modifier, measure, |ui| {
            let style = theme.style(snackbar::SUPPORTING_TEXT_FONT);
            ui.with_content(color, style, |ui| ui.stack(part(TEXT), content));
            if let Some((label, f)) = self.action {
                let text = ButtonStyle::Text.colors(&theme.colors, false);
                Button::text(label)
                    .colors(ButtonColors { content: colors.action, ..text })
                    .padding(ACTION_PADDING)
                    .on_click(move || f())
                    .modifier(part(ACTION))
                    .show(ui);
            }
            if self.close_button {
                let label = ui.label(Label::SnackbarDismiss);
                let mut button = IconButton::standard(icons::CLOSE, label);
                button.on_click = self.on_dismiss;
                Tooltip::new(label).modifier(part(CLOSE)).show(ui, |ui| {
                    ui.with_color(colors.close_button, |ui| button.show(ui));
                });
            }
        });
    }
}

fn arrange(cx: &mut MeasureCx<'_>, c: Constraints, below: bool) -> Size {
    let [text, action, close] = [TEXT, ACTION, CLOSE].map(|id| cx.find(id));
    let [action_size, close_size] =
        [action, close].map(|part| part.map_or(Size::ZERO, |i| cx.measure(i, c.loose())));
    let buttons =
        Size::new(action_size.width + close_size.width, action_size.height.max(close_size.height));
    let end = if close.is_some() { 0.0 } else { ACTION_SPACE };
    let (width, after_text) = if below {
        (c.max().width.min(MAX_WIDTH), SPACE)
    } else {
        (c.max().width.min(SPACE + MAX_WIDTH + end), buttons.width + 2.0 * end)
    };

    let text = text.expect("the message is always there");
    let limit = Size::new((width - SPACE - after_text).max(0.0), f32::INFINITY);
    let text_size = cx.measure(text, Constraints::up_to(limit));
    let text_height = text_size.height + 2.0 * TEXT_PADDING;
    let (top, height) = if below {
        (text_height, buttons.height)
    } else {
        (0.0, text_height.max(buttons.height).max(snackbar::CONTAINER_HEIGHT))
    };
    let text_y = if below { TEXT_PADDING } else { (height - text_size.height) / 2.0 };
    cx.place_start(text, SPACE, text_y, width);
    let mut x = width - end;
    for (part, size) in [(close, close_size), (action, action_size)] {
        if let Some(i) = part {
            x -= size.width;
            cx.place_start(i, x, top + (height - size.height) / 2.0, width);
        }
    }
    Size::new(width, if below { top + height + BELOW_ACTION } else { height })
}

#[doc(alias = "SnackbarHostState")]
#[derive(Clone, Copy, PartialEq)]
pub struct Snackbars {
    queue: State<Queue>,
    place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place(u64);

impl Place {
    const NOWHERE: Self = Self(0);

    fn new() -> Self {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

#[derive(Clone, Copy)]
struct Host {
    id: Place,
    place: Place,
    around: Place,
}

#[derive(Default)]
struct Queue {
    messages: Vec<Message>,
    count: u64,
    hosts: Vec<Host>,
}

#[derive(Clone)]
struct Message {
    id: u64,
    snackbar: Snackbar,
    closed: bool,
    place: Place,
}

impl Queue {
    fn host_of(&self, place: Place) -> Option<Place> {
        let host = self.hosts.iter().rev().find(|host| host.place == place);
        host.or(self.hosts.first()).map(|host| host.id)
    }

    fn remove_host(&mut self, id: Place) {
        let Some(i) = self.hosts.iter().position(|host| host.id == id) else { return };
        let gone = self.hosts.remove(i);
        if self.hosts.iter().all(|host| host.place != gone.place) {
            let messages = self.messages.iter_mut().filter(|m| m.place == gone.place);
            messages.for_each(|message| message.place = gone.around);
        }
    }
}

pub trait UiSnackbars {
    #[track_caller]
    fn snackbars(&mut self) -> Snackbars;
}

impl UiSnackbars for Ui<'_> {
    #[track_caller]
    fn snackbars(&mut self) -> Snackbars {
        match self.local::<Snackbars>() {
            Some(snackbars) => *snackbars,
            None => Snackbars { queue: self.remember(Queue::default), place: Place::NOWHERE },
        }
    }
}

impl Snackbars {
    #[track_caller]
    pub fn around(ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let snackbars = ui.snackbars();
            ui.provide(snackbars, content);
            let place = Modifier::new().align(Align::BOTTOM_CENTER).padding(ui.safe_area());
            let bottom = Stack::new().modifier(place).align(Align::BOTTOM_CENTER);
            bottom.show(ui, |ui| snackbars.host(ui));
        });
    }

    pub fn show(self, snackbar: impl Into<Snackbar>) {
        let (snackbar, place) = (snackbar.into(), self.place);
        self.queue.update(|queue| {
            queue.count += 1;
            queue.messages.push(Message { id: queue.count, snackbar, closed: false, place });
        });
    }

    pub fn dismiss(self) {
        self.dismiss_if(|_| true);
    }

    fn dismiss_if(self, condition: impl Fn(&Message) -> bool) {
        if let Some(f) = self.close_if(condition).and_then(|snackbar| snackbar.on_dismiss) {
            f();
        }
    }

    fn close_if(self, condition: impl Fn(&Message) -> bool) -> Option<Snackbar> {
        let mut closed = None;
        self.queue.update(|queue| {
            if let Some(current) = queue.messages.iter_mut().find(|m| !m.closed)
                && condition(current)
            {
                current.closed = true;
                closed = Some(current.snackbar.clone());
            }
        });
        closed
    }

    #[track_caller]
    pub(crate) fn inside(self, ui: &mut Ui<'_>) -> Self {
        let place = ui.remember(Place::new);
        Self { place: place.peek(), ..self }
    }

    #[doc(alias = "SnackbarHost")]
    #[track_caller]
    pub fn host(self, ui: &mut Ui<'_>) {
        self.host_inside(ui, self);
    }

    #[track_caller]
    pub(crate) fn host_inside(self, ui: &mut Ui<'_>, around: Self) {
        ui.scope(move |ui| {
            let id = ui.remember(Place::new).peek();
            let host = Host { id, place: self.place, around: around.place };
            ui.effect(self.place, move || {
                self.queue.update(|queue| {
                    queue.hosts.retain(|host| host.id != id);
                    queue.hosts.push(host);
                });
            });
            ui.on_dispose(move || {
                self.queue.update(|queue| queue.remove_host(id));
            });
            let messages: Vec<Message> = self.queue.with(|queue| {
                let closed = queue.messages.iter().take_while(|m| m.closed).count();
                let messages = queue.messages.iter().take(closed + 1);
                messages.filter(|m| queue.host_of(m.place) == Some(id)).cloned().collect()
            });
            Stack::new().align(Align::BOTTOM_CENTER).show(ui, |ui| {
                for message in messages {
                    ui.key(message.id, |ui| self.message(ui, message));
                }
            });
        });
    }

    fn message(self, ui: &mut Ui<'_>, message: Message) {
        let Message { id, mut snackbar, closed, .. } = message;
        let is_this = move |message: &Message| message.id == id;
        let motion = ui.theme().motion;
        let (opacity, size) = (ui.anim(0.0), ui.anim(0.0));
        ui.effect(closed, move || {
            let target = if closed { 0.0 } else { 1.0 };
            size.animate_to(target, motion.fast_spatial);
            opacity.animate_to_then(target, motion.fast_effects, move || {
                if closed {
                    self.queue.update(|queue| queue.messages.retain(|m| !is_this(m)));
                }
            });
        });
        let layer = Val::new(move || {
            let scale = CLOSED_SCALE + (1.0 - CLOSED_SCALE) * size.get();
            Layer { alpha: opacity.get(), ..Layer::scale(scale) }
        });

        let duration = snackbar.duration.unwrap_or(match snackbar.action {
            Some(_) => SnackbarDuration::Indefinite,
            None => SnackbarDuration::Short,
        });
        if let Some(seconds) = duration.seconds() {
            let people = untracked(Preferences::current);
            let mut seconds = seconds.max(people.reading_time);
            if snackbar.action.is_some() {
                seconds = seconds.max(people.reaction_time);
            }
            ui.launch((), move || async move {
                sleep(seconds).await;
                self.dismiss_if(is_this);
            });
        }
        snackbar.on_dismiss = Some(Rc::new(move || self.dismiss_if(is_this)));
        if let Some((_, f)) = &mut snackbar.action {
            let action = f.clone();
            *f = Rc::new(move || {
                if self.close_if(is_this).is_some() {
                    action();
                }
            });
        }
        let around = Modifier::new().layer(layer).inert(closed).padding_all(MARGIN);
        snackbar.modifier = around.then(snackbar.modifier);
        snackbar.show(ui);
    }
}
