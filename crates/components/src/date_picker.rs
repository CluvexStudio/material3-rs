use std::ops::RangeInclusive;
use std::rc::Rc;

use material3_icons as icons;
use material3_locale::Label;
use material3_tokens::{ColorKey, date_picker_modal as token, divider};
use material3_ui::{
    Align, Anim, Arrange, Cells, Color, Column, Constraints, Corners, Cross, Insets, Interaction,
    Key, KeyEvent, LazyList, LazyState, MeasureCx, Modifier, Motion, Role, Row, Semantics, Shape,
    Size, State, TextSpec, Ui, Val, untracked,
};

use crate::button::Button;
use crate::calendar::{Calendar, Date, LAST_YEAR, MONTHS_IN_YEAR};
use crate::color::ColorScheme;
use crate::date_range_picker::{DateRange, draw_range};
use crate::divider::Divider;
use crate::icon::Icon;
use crate::icon_button::IconButton;
use crate::surface::Surface;
use crate::text::Text;
use crate::text_field::TextFieldColors;
use crate::theme::{ICON_SIZE, Material};

pub(crate) const DAYS_IN_WEEK: usize = 7;
const WEEKS: usize = 6;
const YEARS_IN_ROW: usize = 3;
pub(crate) const CELL: f32 = 48.0;

pub(crate) const PADDING: f32 = 12.0;
pub(crate) const TITLE_TOP: f32 = 16.0;
pub(crate) const TEXT_START: f32 = 24.0;
const NAVIGATION_HEIGHT: f32 = 56.0;
const YEAR_SPACE: f32 = 16.0;
const YEARS_ALPHA: f32 = 0.6;
const DISABLED_OPACITY: f32 = 0.38;
const PARALLAX: f32 = 48.0;

/// The colors of a [`DatePicker`] and a [`DateRangePicker`](crate::DateRangePicker).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatePickerColors {
    /// The color of the container.
    pub container: Color,
    /// The color of the title.
    pub title: Color,
    /// The color of the headline and of the button that switches the mode.
    pub headline: Color,
    /// The color of the dividers.
    pub divider: Color,
    /// The color of the month and the buttons above the calendar.
    pub navigation: Color,
    /// The color of the letters of the weekdays.
    pub weekday: Color,
    /// The color of the names of the months in a date range picker.
    pub subhead: Color,
    /// The color of the years in the list of years.
    pub year: Color,
    /// The color of the year that contains today.
    pub current_year: Color,
    /// The color of the text of the selected year.
    pub selected_year: Color,
    /// The color of the container of the selected year.
    pub selected_year_container: Color,
    /// The color of the days.
    pub day: Color,
    /// The color of the text of today.
    pub today: Color,
    /// The color of the border around today and the current year.
    pub today_border: Color,
    /// The color of the text of selected days.
    pub selected_day: Color,
    /// The color of the container of selected days.
    pub selected_day_container: Color,
    /// The color of the days between the start and the end of a range.
    pub day_in_range: Color,
    /// The color behind the days of a range.
    pub day_in_range_container: Color,
    /// The colors of the text fields in which dates are typed.
    pub text_field: TextFieldColors,
}

impl DatePickerColors {
    /// Returns the default colors in the color scheme `colors`.
    pub fn new(colors: &ColorScheme) -> Self {
        let get = |key: ColorKey| colors.get(key);
        Self {
            container: get(token::CONTAINER_COLOR),
            title: get(token::HEADER_SUPPORTING_TEXT_COLOR),
            headline: get(token::HEADER_HEADLINE_COLOR),
            divider: get(divider::COLOR),
            navigation: colors.on_surface_variant,
            weekday: get(token::WEEKDAYS_LABEL_TEXT_COLOR),
            subhead: get(token::RANGE_SELECTION_MONTH_SUBHEAD_COLOR),
            year: get(token::YEAR_UNSELECTED_LABEL_TEXT_COLOR),
            current_year: get(token::DATE_TODAY_LABEL_TEXT_COLOR),
            selected_year: get(token::YEAR_SELECTED_LABEL_TEXT_COLOR),
            selected_year_container: get(token::YEAR_SELECTED_CONTAINER_COLOR),
            day: get(token::DATE_UNSELECTED_LABEL_TEXT_COLOR),
            today: get(token::DATE_TODAY_LABEL_TEXT_COLOR),
            today_border: get(token::DATE_TODAY_CONTAINER_OUTLINE_COLOR),
            selected_day: get(token::DATE_SELECTED_LABEL_TEXT_COLOR),
            selected_day_container: get(token::DATE_SELECTED_CONTAINER_COLOR),
            day_in_range: get(token::SELECTION_DATE_IN_RANGE_RANGE_LABEL_TEXT_COLOR),
            day_in_range_container: get(token::RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_COLOR),
            text_field: TextFieldColors::outlined(colors),
        }
    }
}

/// The way in which a date is chosen in a [`DatePicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "DisplayMode")]
pub enum DatePickerMode {
    /// By a click on a day in a calendar.
    #[default]
    Calendar,
    /// By typing the date into a text field.
    Input,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    pub calendar: Calendar,
    pub first_year: i32,
    pub last_year: i32,
}

impl Span {
    fn new(calendar: Calendar) -> Self {
        let year = |date| calendar.split(date).0;
        let (first_year, last_year) = (Date::new(1900, 1, 1), Date::new(2100, 12, 31));
        Self { calendar, first_year: year(first_year), last_year: year(last_year) }
    }

    pub fn months(&self) -> usize {
        ((self.last_year - self.first_year + 1) * MONTHS_IN_YEAR) as usize
    }

    pub fn contains(&self, date: Date) -> bool {
        (self.first_year..=self.last_year).contains(&self.calendar.split(date).0)
    }

    fn index(&self, date: Date) -> usize {
        let (year, month, _) = self.calendar.split(date);
        let index = (year - self.first_year) * MONTHS_IN_YEAR + month as i32 - 1;
        index.clamp(0, self.months() as i32 - 1) as usize
    }

    fn year(&self, index: usize) -> i32 {
        self.first_year + index as i32 / MONTHS_IN_YEAR
    }

    pub fn first_day(&self, index: usize) -> Date {
        self.calendar.join(self.year(index), index as u32 % MONTHS_IN_YEAR as u32 + 1, 1)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Plain,
    InRange,
    Selected,
}

fn look(range: &DateRange, date: Date) -> Look {
    match (range.start, range.end) {
        (start, end) if start == Some(date) || end == Some(date) => Look::Selected,
        (Some(start), Some(end)) if start < date && date < end => Look::InRange,
        _ => Look::Plain,
    }
}

struct Hooks {
    selectable: Rc<dyn Fn(Date) -> bool>,
    change: Rc<dyn Fn(DateRange)>,
}

#[derive(Clone, Copy)]
pub(crate) struct Days {
    pub span: Span,
    pub list: LazyState,
    pub mode: State<DatePickerMode>,
    chosen: State<[DateRange; 2]>,
    fade: Anim<f32>,
    wanted: State<Option<Date>>,
    hooks: State<Hooks>,
}

impl Days {
    pub fn change(self, chosen: DateRange) {
        let change = self.hooks.peek_with(|hooks| hooks.change.clone());
        change(chosen);
    }

    fn click(self, date: Date, range: bool) {
        self.change(match untracked(|| self.chosen()) {
            DateRange { start: Some(start), end: None } if range && start <= date => {
                DateRange::new(start, date)
            }
            _ => DateRange { start: Some(date), end: None },
        });
    }

    fn show(self, chosen: DateRange, motion: Motion) {
        let [_, now] = self.chosen.peek();
        if now == chosen {
            return;
        }
        self.chosen.set([now, chosen]);
        self.fade.snap_to(0.0);
        self.fade.animate_to(1.0, motion);
        let ends = [chosen.start, chosen.end];
        if !ends.into_iter().flatten().any(|date| self.is_in_view(date)) {
            self.show_chosen();
        }
    }

    fn show_chosen(self) {
        if let Some(date) = self.chosen().start {
            self.list.scroll_to(self.span.index(date));
        }
    }

    pub fn is_typing(self) -> bool {
        self.mode.get() == DatePickerMode::Input
    }

    pub fn chosen(self) -> DateRange {
        self.chosen.with(|[_, now]| *now)
    }

    fn is_in_view(self, date: Date) -> bool {
        let index = self.span.index(date);
        self.list.with_visible(|items| items.iter().any(|item| item.index == index))
    }

    pub fn is_selectable(self, date: Date) -> bool {
        let selectable = self.hooks.with(|hooks| hooks.selectable.clone());
        self.span.contains(date) && selectable(date)
    }

    fn color(self, date: Date, of: impl Fn(Look) -> Color + 'static) -> Val<Color> {
        Val::new(move || {
            let [before, now] = self.chosen.get().map(|range| look(&range, date));
            if before == now || before == Look::InRange || now == Look::InRange {
                of(now)
            } else {
                of(before).lerp(of(now), self.fade.get())
            }
        })
    }

    fn neighbor(self, date: Date, step: i32) -> Option<Date> {
        let days = (1..400).map(|n| date.plus_days(n * step));
        days.take_while(|day| self.span.contains(*day)).find(|day| self.is_selectable(*day))
    }

    pub fn month(self, ui: &mut Ui<'_>, index: usize, style: MonthStyle) {
        let first = self.span.first_day(index);
        let (year, month, _) = self.span.calendar.split(first);
        let length = self.span.calendar.month_length(year, month);
        let enabled = |day: &u32| self.is_selectable(first.plus_days(*day as i32));
        let days = (0..length).filter(|day| untracked(|| enabled(day)));
        let enabled = days.fold(0, |all, day| all | 1 << day);
        let month = Month { first, length, enabled, style };
        ui.scope_with(month, move |ui, month| month.show(ui, self));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct MonthStyle {
    pub colors: DatePickerColors,
    pub today: Option<Date>,
    pub range: bool,
}

#[derive(PartialEq)]
struct Month {
    first: Date,
    length: u32,
    enabled: u32,
    style: MonthStyle,
}

impl Month {
    fn show(&self, ui: &mut Ui<'_>, days: Days) {
        let (first, length) = (self.first, self.length as i32);
        let first_weekday = ui.locale().first_weekday as usize;
        let column = (first.weekday() + DAYS_IN_WEEK - first_weekday) % DAYS_IN_WEEK;
        let cells: Rc<[Interaction]> = (0..length).map(|_| ui.interaction()).collect();
        let cell = {
            let cells = cells.clone();
            move |date: Date| {
                let day = usize::try_from(date.days() - first.days()).ok()?;
                cells.get(day).copied()
            }
        };

        ui.watch({
            let cell = cell.clone();
            move || {
                let wanted = days.wanted.get().filter(|date| days.is_in_view(*date));
                if let Some(cell) = wanted.and_then(&cell) {
                    days.wanted.set(None);
                    cell.request_focus();
                }
            }
        });

        let is_rtl = ui.is_rtl();
        let on_key = move |event: &KeyEvent| {
            let step = match event.key {
                Key::Left if event.pressed => -1,
                Key::Right if event.pressed => 1,
                _ => return false,
            };
            let is_focused = |date: &Date| cell(*date).is_some_and(Interaction::is_focused);
            let Some(focused) = (0..length).map(|day| first.plus_days(day)).find(is_focused) else {
                return false;
            };
            if let Some(next) = days.neighbor(focused, if is_rtl { -step } else { step }) {
                match cell(next) {
                    Some(cell) => cell.request_focus(),
                    None => {
                        days.wanted.set(Some(next));
                        if !days.is_in_view(next) {
                            days.list.animate_to(days.span.index(next));
                        }
                    }
                }
            }
            true
        };

        let mut modifier = Modifier::new().height(CELL * WEEKS as f32).on_key(on_key);
        if self.style.range {
            let month = [first, first.plus_days(length - 1)];
            let color = self.style.colors.day_in_range_container;
            modifier =
                modifier.draw_behind(move |c| draw_range(c, days.chosen(), month, column, color));
        }
        ui.layout(modifier, week_grid(column), |ui| {
            for (day, cell) in cells.iter().enumerate() {
                self.day(ui, days, day as u32, *cell);
            }
        });
    }

    fn day(&self, ui: &mut Ui<'_>, days: Days, index: u32, interaction: Interaction) {
        let (theme, locale) = (ui.theme(), ui.locale());
        let date = self.first.plus_days(index as i32);
        let MonthStyle { colors, today, range } = self.style;
        let is_today = today == Some(date);
        let enabled = self.enabled >> index & 1 == 1;
        let faded = move |color: Color| if enabled { color } else { color.fade(DISABLED_OPACITY) };

        let container = days.color(date, move |look| {
            let color = faded(colors.selected_day_container);
            if look == Look::Selected { color } else { color.with_alpha(0.0) }
        });
        let content = days.color(date, move |look| {
            faded(match look {
                Look::Selected => colors.selected_day,
                Look::InRange if enabled => colors.day_in_range,
                _ if is_today && enabled => colors.today,
                _ => colors.day,
            })
        });
        let semantics = Val::new(move || {
            let chosen = days.chosen();
            let look = look(&chosen, date);
            let mut words = Vec::new();
            if range && look != Look::Plain {
                words.push(locale.label(match look {
                    Look::InRange => Label::DateRangePickerDayInRange,
                    _ if chosen.start == Some(date) => Label::DateRangePickerStartHeadline,
                    _ => Label::DateRangePickerEndHeadline,
                }));
            }
            if is_today {
                words.push(locale.label(Label::DatePickerTodayDescription));
            }
            let name = days.span.calendar.format(date, locale.patterns.full, locale);
            words.push(&name);
            Semantics::role(Role::Button).label(words.join(", ")).selected(look == Look::Selected)
        });

        let mut surface = Surface::new()
            .modifier(Modifier::new().semantics(semantics))
            .color(container)
            .content_color(content)
            .shape(theme.corners(token::DATE_CONTAINER_SHAPE))
            .interaction(interaction)
            .enabled(enabled)
            .on_click(move || days.click(date, range));
        if is_today {
            let border = days.color(date, move |look| match look {
                Look::Selected => colors.today_border.with_alpha(0.0),
                _ => colors.today_border,
            });
            surface = surface.border(token::DATE_TODAY_CONTAINER_OUTLINE_WIDTH, border);
        }
        let (modifier, content) = surface.decorate(ui);
        let modifier = modifier
            .size(token::DATE_CONTAINER_WIDTH, token::DATE_CONTAINER_HEIGHT)
            .wrap(Align::CENTER);
        let number = locale.number(index + 1);
        let spec = TextSpec::new(number, theme.style(token::DATE_LABEL_TEXT_FONT));
        ui.text_node(modifier, spec, content);
    }
}

pub(crate) fn column_start(width: f32, column: usize) -> f32 {
    let gap = (width - CELL * DAYS_IN_WEEK as f32) / (DAYS_IN_WEEK + 1) as f32;
    gap + (CELL + gap) * column as f32
}

fn week_grid(first: usize) -> impl Fn(&mut MeasureCx<'_>, Constraints) -> Size {
    move |cx, c| {
        let width = c.max_width;
        for i in 0..cx.len() {
            let size = cx.measure(i, Constraints::up_to(Size::new(CELL, CELL)));
            let (row, column) = ((first + i) / DAYS_IN_WEEK, (first + i) % DAYS_IN_WEEK);
            let x = cx.round(column_start(width, column)) + (CELL - size.width) / 2.0;
            let y = CELL * row as f32 + (CELL - size.height) / 2.0;
            cx.place_start(i, x, y, width);
        }
        c.constrain(Size::new(width, CELL))
    }
}

pub(crate) fn weekdays(ui: &mut Ui<'_>, color: Color) {
    let (locale, style) = (ui.locale(), ui.theme().style(token::WEEKDAYS_LABEL_TEXT_FONT));
    ui.layout(Modifier::new(), week_grid(0), |ui| {
        for day in 0..DAYS_IN_WEEK {
            let day = (locale.first_weekday as usize + day) % DAYS_IN_WEEK;
            let name = Semantics::default().label(locale.weekdays[day]);
            let spec = TextSpec::new(locale.weekdays_narrow[day], style.clone());
            ui.text_node(Modifier::new().semantics(name), spec, color);
        }
    });
}

pub(crate) struct Header {
    pub min_height: f32,
    pub start: f32,
    pub top: f32,
    pub title: Rc<str>,
}

#[derive(Clone)]
pub(crate) struct Setup {
    pub modifier: Modifier,
    pub calendar: Option<Calendar>,
    pub years: Option<RangeInclusive<i32>>,
    pub today: Option<Date>,
    pub month: Option<Date>,
    pub on_month: Option<Rc<dyn Fn(Date)>>,
    pub selectable: Option<Rc<dyn Fn(Date) -> bool>>,
    pub mode: Option<DatePickerMode>,
    pub switchable: bool,
    pub autofocus: bool,
    pub title: Option<Rc<str>>,
    pub headline: Option<Rc<str>>,
    pub colors: Option<DatePickerColors>,
    pub in_dialog: bool,
}

impl Setup {
    pub fn new() -> Self {
        Self {
            modifier: Modifier::new(),
            calendar: None,
            years: None,
            today: None,
            month: None,
            on_month: None,
            selectable: None,
            mode: None,
            switchable: true,
            autofocus: true,
            title: None,
            headline: None,
            colors: None,
            in_dialog: false,
        }
    }

    pub fn span(&self, ui: &Ui<'_>) -> Span {
        let span = Span::new(self.calendar.unwrap_or_else(|| Calendar::of(ui.locale())));
        match &self.years {
            None => span,
            Some(years) => {
                let first_year = (*years.start()).clamp(-LAST_YEAR, LAST_YEAR);
                let last_year = (*years.end()).clamp(first_year, LAST_YEAR);
                Span { first_year, last_year, ..span }
            }
        }
    }

    pub fn style(&self, ui: &Ui<'_>, range: bool) -> MonthStyle {
        let colors = self.colors.unwrap_or_else(|| DatePickerColors::new(&ui.colors()));
        MonthStyle { colors, today: self.today, range }
    }

    pub fn days(
        &self,
        ui: &mut Ui<'_>,
        span: Span,
        chosen: DateRange,
        change: impl Fn(DateRange) + 'static,
    ) -> Days {
        let mode = self.mode.unwrap_or_default();
        let first = self.month.or(chosen.start).or(self.today).unwrap_or_else(|| Date::today(0.0));
        let selectable = self.selectable.clone().unwrap_or_else(|| Rc::new(|_| true));
        let mut hooks = Some(Hooks { selectable, change: Rc::new(change) });
        let days = Days {
            span,
            list: ui.lazy_state_at(span.index(first)),
            mode: ui.remember(|| mode),
            chosen: ui.remember(|| [chosen; 2]),
            fade: ui.anim(1.0),
            wanted: ui.remember(|| None),
            hooks: ui.remember(|| hooks.take().expect("called once")),
        };
        if let Some(hooks) = hooks {
            days.hooks.update(|old| *old = hooks);
        }
        let motion = ui.theme().motion.default_effects;
        ui.effect(chosen, move || days.show(chosen, motion));
        let month = self.month.map(|month| span.index(month));
        ui.effect(month, move || {
            if let Some(month) = month.filter(|month| *month != days.list.first()) {
                days.list.scroll_to(month);
            }
        });
        if let Some(f) = self.on_month.clone() {
            ui.on_change(move || days.list.first(), move |index| f(span.first_day(index)));
        }
        ui.effect(mode, move || days.mode.set(mode));
        days
    }

    pub fn show(
        &self,
        ui: &mut Ui<'_>,
        days: Days,
        colors: DatePickerColors,
        header: Header,
        headline: impl FnOnce(&mut Ui<'_>),
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        let modifier = self.modifier.clone().width_in(token::CONTAINER_WIDTH, f32::INFINITY);
        let modifier = modifier.background(colors.container, Shape::RECT);
        Column::new().modifier(modifier).show(ui, |ui| {
            self.header(ui, days, colors, header, headline);
            content(ui);
        });
    }

    fn header(
        &self,
        ui: &mut Ui<'_>,
        days: Days,
        colors: DatePickerColors,
        header: Header,
        headline: impl FnOnce(&mut Ui<'_>),
    ) {
        let Header { min_height, start, top, title } = header;
        let has_headline = self.headline.as_ref().is_none_or(|text| !text.is_empty());
        let min_height = if title.is_empty() { 0.0 } else { min_height };
        let modifier = Modifier::new().fill_width().default_min_size(0.0, min_height);
        Column::new().modifier(modifier).arrange(Arrange::SpaceBetween).show(ui, |ui| {
            let is_empty = title.is_empty() && !has_headline && !self.switchable;
            if !title.is_empty() {
                Text::new(title)
                    .style(token::HEADER_SUPPORTING_TEXT_FONT)
                    .color(colors.title)
                    .modifier(Modifier::new().padding(Insets::new(start, top, PADDING, 0.0)))
                    .show(ui);
            }
            ui.column(|ui| {
                let row = Row::new().fill_width().arrange(Arrange::END).align(Cross::CENTER);
                row.show(ui, |ui| {
                    if has_headline {
                        let padding = Insets::new(start, 0.0, PADDING, PADDING);
                        ui.stack(Modifier::new().weight(1.0).padding(padding), headline);
                    }
                    if self.switchable {
                        ui.with_color(colors.headline, |ui| mode_button(ui, days));
                    }
                });
                if !is_empty {
                    Divider::horizontal().color(colors.divider).show(ui);
                }
            });
        });
    }
}

fn mode_button(ui: &mut Ui<'_>, days: Days) {
    let (icon, label, other) = match days.mode.get() {
        DatePickerMode::Calendar => {
            (icons::EDIT, Label::DatePickerSwitchToInputMode, DatePickerMode::Input)
        }
        DatePickerMode::Input => {
            (icons::DATE_RANGE, Label::DatePickerSwitchToCalendarMode, DatePickerMode::Calendar)
        }
    };
    let button = IconButton::standard(icon, ui.label(label)).on_click(move || {
        days.mode.set(other);
        days.show_chosen();
    });
    ui.stack(Modifier::new().padding(Insets::new(0.0, 0.0, PADDING, PADDING)), |ui| {
        button.tooltip().show(ui);
    });
}

pub(crate) fn switch(
    ui: &mut Ui<'_>,
    typing: bool,
    slides: bool,
    calendar: impl FnOnce(&mut Ui<'_>),
    input: impl FnOnce(&mut Ui<'_>),
) {
    let motion = ui.theme().motion;
    let (spatial, enter) = match slides {
        true => (motion.default_spatial, motion.default_effects),
        false => (motion.fast_effects, motion.fast_effects),
    };
    let progress = ui.animate(typing as u8 as f32, spatial);
    let is_moving = ui.derive(move || progress.is_running()).get();

    let part = |ui: &mut Ui<'_>, id: bool| {
        let visible = typing == id;
        let fade = if visible { enter } else { motion.fast_effects };
        let alpha = ui.animate(visible as u8 as f32, fade);
        let modifier = Modifier::new().layout_id(id as u32).alpha(alpha).inert(!visible);
        (visible || is_moving).then_some(modifier)
    };
    let parts = [false, true].map(|id| ui.key(id, |ui| part(ui, id)));

    let place = move |cx: &mut MeasureCx<'_>, c: Constraints| {
        let [Some(calendar), Some(input)] = [0, 1].map(|id| cx.find(id)) else {
            let size = cx.measure(0, c);
            cx.place(0, 0.0, 0.0);
            return size;
        };
        let (from, to) = (cx.measure(calendar, c), cx.measure(input, c));
        let progress = progress.get();
        let (mut up, mut down, mut height) = (0.0, 0.0, from.height.max(to.height));
        if slides {
            (up, down) = (PARALLAX * progress, to.height * (1.0 - progress));
            height = from.height + (to.height - from.height) * progress;
        }
        cx.place(calendar, 0.0, cx.round(-up));
        cx.place(input, 0.0, cx.round(down));
        Size::new(from.width.max(to.width), cx.round(height))
    };
    ui.layout(Modifier::new().when(is_moving, |m| m.clip(Shape::RECT)), place, |ui| {
        let [first, second] = parts;
        if let Some(modifier) = first {
            ui.stack(modifier, calendar);
        }
        if let Some(modifier) = second {
            ui.stack(modifier, input);
        }
    });
}

macro_rules! date_picker_setters {
    () => {
        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: material3_ui::Modifier) -> Self {
            self.setup.modifier = self.setup.modifier.then(modifier);
            self
        }

        /// Sets the calendar. By default it follows from the language, see
        /// [`Calendar::of`](crate::Calendar::of).
        pub fn calendar(mut self, calendar: crate::calendar::Calendar) -> Self {
            self.setup.calendar = Some(calendar);
            self
        }

        /// Sets the years that can be chosen, counted in the calendar of the picker.
        ///
        /// The default is 1900 to 2100 of the Gregorian calendar. The limits are -9999 and 9999.
        pub fn years(mut self, years: std::ops::RangeInclusive<i32>) -> Self {
            self.setup.years = Some(years);
            self
        }

        /// Sets the day that is marked as today. By default no day is marked. See [`Date::today`].
        pub fn today(mut self, today: Date) -> Self {
            self.setup.today = Some(today);
            self
        }

        /// Sets the month that is shown, as any day in it. The picker goes there whenever this
        /// changes.
        ///
        /// By default the picker starts with the month of the chosen date, or else of today.
        pub fn month(mut self, month: Date) -> Self {
            self.setup.month = Some(month);
            self
        }

        /// Calls `f` with the first day of the month when another month comes into view.
        pub fn on_month(mut self, f: impl Fn(Date) + 'static) -> Self {
            self.setup.on_month = Some(std::rc::Rc::new(f));
            self
        }

        /// Sets which dates can be chosen. By default all can.
        pub fn selectable(mut self, selectable: impl Fn(Date) -> bool + 'static) -> Self {
            self.setup.selectable = Some(std::rc::Rc::new(selectable));
            self
        }

        /// Sets the mode. The default is [`DatePickerMode::Calendar`].
        ///
        /// The user can change it unless [`switchable`](Self::switchable) is off.
        pub fn mode(mut self, mode: DatePickerMode) -> Self {
            self.setup.mode = Some(mode);
            self
        }

        /// Sets whether there is a button that switches the mode. The default is `true`.
        pub fn switchable(mut self, switchable: bool) -> Self {
            self.setup.switchable = switchable;
            self
        }

        /// Sets whether the text field takes the focus in [`DatePickerMode::Input`]. The default is
        /// `true`.
        pub fn autofocus(mut self, autofocus: bool) -> Self {
            self.setup.autofocus = autofocus;
            self
        }

        /// Sets the title above the headline. An empty text removes it.
        ///
        /// The default is a text such as "Select date" in the current language.
        pub fn title(mut self, title: impl Into<std::rc::Rc<str>>) -> Self {
            self.setup.title = Some(title.into());
            self
        }

        /// Sets the headline. An empty text removes it. By default it shows the chosen date.
        pub fn headline(mut self, headline: impl Into<std::rc::Rc<str>>) -> Self {
            self.setup.headline = Some(headline.into());
            self
        }

        /// Sets the colors. By default they follow from the theme.
        pub fn colors(mut self, colors: DatePickerColors) -> Self {
            self.setup.colors = Some(colors);
            self
        }
    };
}
pub(crate) use date_picker_setters;

/// A calendar in which a date is chosen, with a text field to type it instead.
///
/// To show it in a dialog, use [`DatePickerDialog`](crate::DatePickerDialog).
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let date = ui.remember(|| None);
/// DatePicker::new(date.get())
///     .today(Date::today(0.0))
///     .on_change(move |new| date.set(new))
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the picker"]
pub struct DatePicker {
    pub(crate) date: Option<Date>,
    pub(crate) on_change: Option<Rc<dyn Fn(Option<Date>)>>,
    pub(crate) setup: Setup,
}

impl DatePicker {
    /// Creates a date picker with the chosen date, or `None` if there is none yet.
    ///
    /// A date outside of [`years`](Self::years) counts as `None`.
    pub fn new(date: Option<Date>) -> Self {
        Self { date, on_change: None, setup: Setup::new() }
    }

    /// Calls `f` with the new date when it changes. While a typed date is incomplete or wrong, `f`
    /// receives `None`.
    pub fn on_change(mut self, f: impl Fn(Option<Date>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    date_picker_setters!();

    /// Adds the date picker to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.scope(move |ui| self.build(ui)));
    }

    fn build(&self, ui: &mut Ui<'_>) {
        let (setup, on_change) = (&self.setup, self.on_change.clone());
        let span = setup.span(ui);
        let style = setup.style(ui, false);
        let start = self.date.filter(|date| span.contains(*date));
        let change = move |chosen: DateRange| on_change.iter().for_each(|f| f(chosen.start));
        let days = setup.days(ui, span, DateRange { start, end: None }, change);
        let typing = days.is_typing();
        let title = if typing { Label::DateInputTitle } else { Label::DatePickerTitle };
        let header = Header {
            min_height: token::HEADER_CONTAINER_HEIGHT,
            start: TEXT_START,
            top: TITLE_TOP,
            title: setup.title.clone().unwrap_or_else(|| ui.label(title).into()),
        };
        let (text_field, autofocus) = (style.colors.text_field, setup.autofocus);
        setup.show(
            ui,
            days,
            style.colors,
            header,
            |ui| self.show_headline(ui, days, start, style.colors.headline),
            |ui| {
                let calendar = |ui: &mut Ui<'_>| calendar(ui, days, style);
                switch(ui, typing, true, calendar, |ui| {
                    days.input(ui, &[Label::DateInputLabel], text_field, autofocus);
                });
            },
        );
    }

    fn show_headline(&self, ui: &mut Ui<'_>, days: Days, date: Option<Date>, color: Color) {
        let (calendar, locale) = (days.span.calendar, ui.locale());
        let (headline, description, nothing) = match days.is_typing() {
            false => (
                Label::DatePickerHeadline,
                Label::DatePickerHeadlineDescription,
                Label::DatePickerNoSelectionDescription,
            ),
            true => (
                Label::DateInputHeadline,
                Label::DateInputHeadlineDescription,
                Label::DateInputNoInputDescription,
            ),
        };
        let text = self.setup.headline.clone().unwrap_or_else(|| match date {
            Some(date) => calendar.format(date, locale.patterns.date, locale).into(),
            None => locale.label(headline).into(),
        });
        let name = match date {
            Some(date) => calendar.format(date, locale.patterns.full, locale),
            None => locale.label(nothing).to_owned(),
        };
        let name = locale.format(description, &[&name]);
        Text::new(text)
            .style(token::HEADER_HEADLINE_FONT)
            .color(color)
            .max_lines(1)
            .modifier(Modifier::new().semantics(Semantics::role(Role::Status).label(name)))
            .show(ui);
    }
}

fn calendar(ui: &mut Ui<'_>, days: Days, style: MonthStyle) {
    let choosing_year = ui.remember(|| false);
    let year_button = ui.interaction();
    let page = ui.derive(move || days.list.page());
    ui.column(|ui| {
        ui.scope(move |ui| {
            let color = style.colors.navigation;
            ui.with_color(color, |ui| navigation(ui, days, page, choosing_year, year_button));
        });
        ui.stack(Modifier::new(), |ui| {
            let modifier =
                Modifier::new().padding(Insets::horizontal(PADDING)).inert(choosing_year);
            Column::new().modifier(modifier).show(ui, |ui| {
                weekdays(ui, style.colors.weekday);
                LazyList::row(days.span.months())
                    .modifier(Modifier::new().focus_group())
                    .state(days.list)
                    .paged()
                    .show(ui, move |ui, index| days.month(ui, index, style));
            });
            ui.scope(move |ui| {
                unfold(ui, choosing_year.get(), move |ui| {
                    years(ui, days.span, style, page, move |year| {
                        let month = page.peek() as i32 % MONTHS_IN_YEAR;
                        let index = (year - days.span.first_year) * MONTHS_IN_YEAR + month;
                        days.list.scroll_to(index as usize);
                        choosing_year.set(false);
                        year_button.request_focus();
                    });
                });
            });
        });
    });
}

fn navigation(
    ui: &mut Ui<'_>,
    days: Days,
    page: State<usize>,
    choosing_year: State<bool>,
    year_button: Interaction,
) {
    let (locale, page, open) = (ui.locale(), page.get(), choosing_year.get());
    let modifier =
        Modifier::new().padding(Insets::horizontal(PADDING)).fill_width().height(NAVIGATION_HEIGHT);
    let row = Row::new().modifier(modifier).arrange(Arrange::SpaceBetween).align(Cross::CENTER);
    row.show(ui, |ui| {
        let (icon, action) = if open {
            (icons::ARROW_DROP_UP, Label::DatePickerSwitchToDaySelection)
        } else {
            (icons::ARROW_DROP_DOWN, Label::DatePickerSwitchToYearSelection)
        };
        let first = days.span.first_day(page);
        let month: Rc<str> = days.span.calendar.month_title(first, locale).into();
        let semantics = Semantics::default().value(month.clone()).expanded(open);
        let color = ui.content_color();
        Button::text(locale.label(action))
            .modifier(Modifier::new().semantics(semantics))
            .interaction(year_button)
            .shape(Corners::FULL)
            .padding(Insets::horizontal(PADDING))
            .on_click(move || choosing_year.toggle())
            .show_with(ui, |ui| {
                Text::new(month).color(color.clone()).show(ui);
                Icon::new(icon).size(ICON_SIZE).tint(color).show(ui);
            });
        if open {
            return;
        }
        let last = days.span.months() - 1;
        let turn = move |step: isize| {
            move || days.list.animate_to(days.list.target().saturating_add_signed(step).min(last))
        };
        ui.row(|ui| {
            let previous = locale.label(Label::DatePickerSwitchToPreviousMonth);
            let button = IconButton::standard(icons::KEYBOARD_ARROW_LEFT, previous);
            button.tooltip().enabled(page > 0).on_click(turn(-1)).show(ui);
            let next = locale.label(Label::DatePickerSwitchToNextMonth);
            let button = IconButton::standard(icons::KEYBOARD_ARROW_RIGHT, next);
            button.tooltip().enabled(page < last).on_click(turn(1)).show(ui);
        });
    });
}

fn unfold(ui: &mut Ui<'_>, open: bool, content: impl FnOnce(&mut Ui<'_>)) {
    let motion = ui.theme().motion;
    ui.presence(open, motion.default_effects, motion.default_effects, |ui, height| {
        let alpha = ui.anim(YEARS_ALPHA);
        ui.effect(open, move || match open {
            true => alpha.animate_to(1.0, motion.default_effects),
            false => alpha.animate_to(0.0, motion.fast_effects),
        });
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let size = cx.measure(0, c);
            let visible = cx.round(size.height * height.get());
            cx.place(0, 0.0, visible - size.height);
            Size::new(size.width, visible)
        };
        ui.layout(Modifier::new().alpha(alpha).inert(!open).clip(Shape::RECT), measure, content);
    });
}

fn years(
    ui: &mut Ui<'_>,
    span: Span,
    style: MonthStyle,
    page: State<usize>,
    choose: impl Fn(i32) + 'static,
) {
    let (theme, locale, colors) = (ui.theme(), ui.locale(), style.colors);
    let shown = span.year(page.peek());
    let current = style.today.map(|today| span.calendar.split(today).0);
    let list = ui.lazy_state_at(((shown - span.first_year) as usize).saturating_sub(YEARS_IN_ROW));
    let was_focused = ui.remember(|| false);
    let choose = Rc::new(choose);

    let year = move |ui: &mut Ui<'_>, index: usize| {
        let year = span.first_year + index as i32;
        let is_shown = move || span.year(page.get()) == year;
        let pick = move |shown: Color, other: Color| {
            Val::new(move || if is_shown() { shown } else { other })
        };
        let interaction = ui.interaction();
        if year == shown && !was_focused.peek() {
            ui.effect((), move || {
                was_focused.set(true);
                interaction.request_focus();
            });
        }

        let number = locale.number(year);
        let name = locale.format(Label::DatePickerNavigateToYearDescription, &[&number]);
        let semantics = Semantics::role(Role::Button).label(name);
        let semantics = Val::new(move || semantics.clone().selected(is_shown()));
        let (is_current, container) = (current == Some(year), colors.selected_year_container);
        let choose = choose.clone();
        let mut surface = Surface::new()
            .modifier(
                Modifier::new()
                    .padding(Insets::new(0.0, 0.0, 0.0, YEAR_SPACE))
                    .size(token::YEAR_CONTAINER_WIDTH, token::YEAR_CONTAINER_HEIGHT)
                    .semantics(semantics),
            )
            .color(pick(container, container.with_alpha(0.0)))
            .content_color(pick(
                colors.selected_year,
                if is_current { colors.current_year } else { colors.year },
            ))
            .shape(theme.corners(token::YEAR_STATE_LAYER_SHAPE))
            .interaction(interaction)
            .on_click(move || choose(year));
        if is_current {
            let border = colors.today_border;
            surface = surface.border(
                token::DATE_TODAY_CONTAINER_OUTLINE_WIDTH,
                pick(border.with_alpha(0.0), border),
            );
        }
        let (modifier, content) = surface.decorate(ui);
        let spec = TextSpec::new(number, theme.style(token::YEAR_LABEL_TEXT_FONT));
        ui.text_node(modifier.fill().wrap(Align::CENTER), spec, content);
    };

    let name = Semantics::role(Role::List).label(ui.label(Label::DatePickerYearPickerPaneTitle));
    let modifier = Modifier::new()
        .fill_width()
        .height(CELL * (1 + WEEKS) as f32)
        .background(colors.container, Shape::RECT)
        .block_input()
        .semantics(name)
        .focus_group();
    Column::new().modifier(modifier).show(ui, |ui| {
        LazyList::column((span.last_year - span.first_year + 1) as usize)
            .state(list)
            .cells(Cells::Count(YEARS_IN_ROW))
            .align(Cross::CENTER)
            .modifier(Modifier::new().weight(1.0).padding(Insets::horizontal(PADDING)))
            .show(ui, year);
        Divider::horizontal().color(colors.divider).show(ui);
    });
}
