use std::cell::Cell;
use std::rc::Rc;

use material3_tokens::{ShapeKey, TypeKey};
use material3_ui::{
    Align, Click, Color, Key, KeyEvent, LazyList, LazyState, Modifier, Motion, Role, Semantics,
    Shape, TextSpec, TextStyle, Ui, Val, untracked,
};

use crate::color::ColorScheme;
use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::theme::Material;

const WIDTH: f32 = 100.0;
const HEIGHT: f32 = 120.0;
const ITEM_HEIGHT: f32 = 52.0;
const DISABLED_OPACITY: f32 = 0.38;
const PAGES: usize = 100_000;

/// The colors of a [`ScrollField`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollFieldColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the values around the selected one.
    pub content: Color,
    /// The color of the selected value.
    pub selected_content: Color,
    /// The color of the container if the wheel is disabled.
    pub disabled_container: Color,
    /// The color of the values around the selected one if the wheel is disabled.
    pub disabled_content: Color,
    /// The color of the selected value if the wheel is disabled.
    pub disabled_selected_content: Color,
}

impl ScrollFieldColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        Self {
            container: c.surface_container_lowest,
            content: c.outline,
            selected_content: c.on_surface,
            disabled_container: c.surface_container_lowest.fade(DISABLED_OPACITY),
            disabled_content: c.on_surface.fade(DISABLED_OPACITY),
            disabled_selected_content: c.on_surface.fade(DISABLED_OPACITY),
        }
    }
}

type Words = Rc<dyn Fn(usize) -> String>;

/// A wheel that is turned to choose one of several values, for example a minute.
///
/// The values are the numbers from 0 to `count - 1` and repeat without an end. The wheel is 100 dp
/// wide and 120 dp high.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let minute = ui.remember(|| 30);
/// ScrollField::new(60, minute).label("Minute").on_change(move |value| minute.set(value)).show(ui);
/// # }
/// ```
#[must_use = "call `show` to add the wheel"]
pub struct ScrollField {
    count: usize,
    selected: Val<usize>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(usize)>>,
    text: Option<Words>,
    description: Option<Words>,
    item_height: f32,
    max_fling: usize,
    motion: Option<Motion>,
    colors: Option<ScrollFieldColors>,
}

impl ScrollField {
    /// Creates a wheel with `count` values, of which the one at index `selected` is chosen.
    ///
    /// If `selected` is too large, the last value is chosen. Without values the wheel is empty.
    pub fn new(count: usize, selected: impl Into<Val<usize>>) -> Self {
        Self {
            count,
            selected: selected.into(),
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            on_change: None,
            text: None,
            description: None,
            item_height: ITEM_HEIGHT,
            max_fling: 1,
            motion: None,
            colors: None,
        }
    }

    setters!(modifier label enabled);

    /// Calls `f` with the index of the new value as soon as the wheel turns to it.
    pub fn on_change(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Sets the text of a value from its index. The default is the index with at least two digits.
    pub fn text(mut self, text: impl Fn(usize) -> String + 'static) -> Self {
        self.text = Some(Rc::new(text));
        self
    }

    /// Sets what screen readers announce for a value, from its index. The default is the text.
    pub fn description(mut self, description: impl Fn(usize) -> String + 'static) -> Self {
        self.description = Some(Rc::new(description));
        self
    }

    /// Sets the height of a value in dp. The default is 52 dp.
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = height;
        self
    }

    /// Sets how many values a fling turns the wheel by at most. The default is 1.
    pub fn max_fling(mut self, items: usize) -> Self {
        self.max_fling = items;
        self
    }

    /// Sets the motion with which a value grows and shrinks. By default it follows from the theme.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: ScrollFieldColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the wheel to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.key(self.count, |ui| self.build(ui)));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let Self { count, selected, enabled, on_change, label, .. } = self;
        let (theme, locale) = (ui.theme(), ui.locale());
        let colors = self.colors.unwrap_or_else(|| ScrollFieldColors::new(&theme.colors));
        let shape = Shape::from(theme.corners(ShapeKey::CornerLarge));
        let container = if enabled { colors.container } else { colors.disabled_container };
        let modifier = self.modifier.size(WIDTH, HEIGHT);
        if count == 0 {
            return ui.space(modifier.background(container, shape));
        }

        let interaction = ui.interaction();
        let selected = Val::new(move || selected.get().min(count - 1));
        let first = untracked(|| selected.get());
        let pages = count * (PAGES / count).max(3);
        let wheel = ui.lazy_state_at(pages / count / 2 * count + first);
        let turn_to = move |value: usize| {
            let page = untracked(|| wheel.target());
            let turn = page - page % count;
            let turns = [turn.checked_sub(count), Some(turn), Some(turn + count)];
            let places = turns.into_iter().flatten().map(|turn| turn + value);
            let nearest = places.filter(|&p| p < pages).min_by_key(|p| p.abs_diff(page));
            wheel.animate_to(nearest.unwrap_or(page));
        };
        let known = ui.memo((), |_| Cell::new(first));
        ui.watch(move || {
            let (page, selected) = (wheel.target(), selected.get());
            let (value, at_rest) = (page % count, wheel.page_position() == page as f32);
            if known.get() != value {
                known.set(value);
                on_change.iter().for_each(|f| untracked(|| f(value)));
            } else if value != selected && at_rest {
                known.set(selected);
                turn_to(selected);
            }
        });

        let digits = move |value: usize, least: usize| locale.number(format!("{value:0least$}"));
        let description = self.description.or_else(|| self.text.clone());
        let description = description.unwrap_or_else(|| Rc::new(move |value| digits(value, 1)));
        let text = self.text.unwrap_or_else(|| Rc::new(move |value| digits(value, 2)));
        let semantics = Val::new(move || {
            let value = wheel.target() % count;
            let mut semantics = Semantics::role(Role::Slider)
                .range(value as f32, 0.0, (count - 1) as f32)
                .step(1.0)
                .value(description(value))
                .disabled(!enabled)
                .on_set(move |value| turn_to((value.round() as usize).min(count - 1)));
            semantics.label = label.clone();
            semantics
        });
        let on_key = move |event: &KeyEvent| {
            let page = untracked(|| wheel.target());
            let next = match event.key {
                Key::Down => (page + 1).min(pages - 1),
                Key::Up => page.saturating_sub(1),
                _ => return false,
            };
            if event.pressed {
                wheel.animate_to(next);
            }
            true
        };

        let mut modifier =
            modifier.semantics(semantics).clip(shape.clone()).background(container, shape.clone());
        if enabled {
            modifier = modifier.focusable(interaction).on_key(on_key);
        }
        let content = ui.content_color();
        modifier = feedback(modifier, &theme, interaction, content, Area::Bounds);
        modifier = focus_ring(modifier, ui, &theme, interaction, &shape.into());

        let item = Rc::new(Item {
            wheel,
            styles: [
                theme.style(TypeKey::DisplayMedium),
                theme.style(TypeKey::DisplayLargeEmphasized),
            ],
            colors: if enabled {
                [colors.content, colors.selected_content]
            } else {
                [colors.disabled_content, colors.disabled_selected_content]
            },
            motion: self.motion.unwrap_or(theme.motion.fast_spatial),
        });
        let list = Modifier::new().fill().inert(!enabled).semantics(Semantics::hidden());
        ui.stack(modifier, |ui| {
            LazyList::column(pages)
                .state(wheel)
                .page_extent(self.item_height)
                .max_fling(self.max_fling)
                .modifier(list)
                .show(ui, move |ui, page| item.show(ui, page, text(page % count)));
        });
    }
}

struct Item {
    wheel: LazyState,
    styles: [TextStyle; 2],
    colors: [Color; 2],
    motion: Motion,
}

impl Item {
    fn show(self: &Rc<Self>, ui: &mut Ui<'_>, page: usize, text: String) {
        let (wheel, motion) = (self.wheel, self.motion);
        let share = move || if wheel.page() == page { 1.0 } else { 0.0 };
        let selected = ui.anim(untracked(share));
        ui.watch(move || selected.animate_to(share(), motion));

        let (style, color) = (self.clone(), self.clone());
        let style = Val::new(move || {
            let [small, large] = &style.styles;
            small.lerp(large, selected.get().max(0.0))
        });
        let color = Val::new(move || {
            let [around, middle] = color.colors;
            around.lerp(middle, selected.get().clamp(0.0, 1.0))
        });
        let click = Click::new(ui.interaction(), move || wheel.animate_to(page)).focusable(false);
        let spec = TextSpec::new(text, self.styles[0].clone());
        let spec = TextSpec { live_style: Some(style), wrap: false, ..spec };
        ui.text_node(
            Modifier::new().fill().click(click).wrap_unbounded(Align::CENTER),
            spec,
            color,
        );
    }
}
