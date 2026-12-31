use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::date_picker_modal as token;
use material3_ui::{
    Brush, Canvas, Color, Column, Flow, Insets, LazyList, Modifier, Rect, Role, Semantics, Ui,
};

use crate::calendar::Date;
use crate::date_picker::{
    CELL, DAYS_IN_WEEK, DatePickerColors, DatePickerMode, Days, Header, MonthStyle, PADDING, Setup,
    TEXT_START, TITLE_TOP, column_start, date_picker_setters, switch, weekdays,
};
use crate::text::Text;
use crate::theme::Material;

const START: Label = Label::DateRangePickerStartHeadline;
const END: Label = Label::DateRangePickerEndHeadline;
const PAGE_START: f32 = 64.0;
const HEADER_HEIGHT: f32 = token::RANGE_SELECTION_HEADER_CONTAINER_HEIGHT - 60.0;
const HEADLINE_SPACE: f32 = 4.0;
const SUBHEAD_PADDING: Insets = Insets::new(24.0, 20.0, 0.0, 8.0);

/// The first and the last day of a range of dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DateRange {
    /// The first day, or `None` if nothing is chosen.
    pub start: Option<Date>,
    /// The last day, or `None` if it is not chosen yet.
    pub end: Option<Date>,
}

impl DateRange {
    /// Creates a range from `start` to `end`, both included.
    pub const fn new(start: Date, end: Date) -> Self {
        Self { start: Some(start), end: Some(end) }
    }
}

/// A list of months in which the first and the last day of a range are chosen.
///
/// The list scrolls, so the picker needs a limited height. To show it in a dialog, use
/// [`DatePickerDialog::range`](crate::DatePickerDialog::range).
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let stay = ui.remember(DateRange::default);
/// DateRangePicker::new(stay.get())
///     .on_change(move |range| stay.set(range))
///     .modifier(Modifier::new().height(480.0))
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the picker"]
pub struct DateRangePicker {
    pub(crate) range: DateRange,
    pub(crate) on_change: Option<Rc<dyn Fn(DateRange)>>,
    pub(crate) setup: Setup,
}

impl DateRangePicker {
    /// Creates a picker with the chosen range.
    ///
    /// A range without a start, or with a start after its end, counts as empty.
    pub fn new(range: DateRange) -> Self {
        Self { range, on_change: None, setup: Setup::new() }
    }

    /// Calls `f` with the new range when it changes.
    ///
    /// The first click sets the start and removes the end. The second one sets the end, unless it
    /// is on an earlier day, which becomes the new start.
    pub fn on_change(mut self, f: impl Fn(DateRange) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    date_picker_setters!();

    /// Adds the date range picker to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.scope(move |ui| self.build(ui)));
    }

    fn build(&self, ui: &mut Ui<'_>) {
        let (setup, on_change) = (&self.setup, self.on_change.clone());
        let span = setup.span(ui);
        let style = setup.style(ui, true);
        let within = |date: Option<Date>| date.filter(|date| span.contains(*date));
        let range = match (within(self.range.start), within(self.range.end)) {
            (Some(start), Some(end)) if start > end => DateRange::default(),
            (None, _) => DateRange::default(),
            (start, end) => DateRange { start, end },
        };
        let change = move |chosen| on_change.iter().for_each(|f| f(chosen));
        let days = setup.days(ui, span, range, change);
        let typing = days.is_typing();
        let title = if typing { Label::DateRangeInputTitle } else { Label::DateRangePickerTitle };
        let (start, top) =
            if setup.in_dialog { (TEXT_START, TITLE_TOP) } else { (PAGE_START, 0.0) };
        let header = Header {
            min_height: HEADER_HEIGHT + top,
            start,
            top,
            title: setup.title.clone().unwrap_or_else(|| ui.label(title).into()),
        };
        let (text_field, autofocus) = (style.colors.text_field, setup.autofocus);
        setup.show(
            ui,
            days,
            style.colors,
            header,
            |ui| self.show_headline(ui, days, range, style.colors.headline),
            |ui| {
                let calendar = |ui: &mut Ui<'_>| calendar(ui, days, style);
                switch(ui, typing, false, calendar, |ui| {
                    days.input(ui, &[START, END], text_field, autofocus);
                });
            },
        );
    }

    fn show_headline(&self, ui: &mut Ui<'_>, days: Days, range: DateRange, color: Color) {
        let (calendar, locale) = (days.span.calendar, ui.locale());
        let nothing = match days.is_typing() {
            false => Label::DatePickerNoSelectionDescription,
            true => Label::DateInputNoInputDescription,
        };
        let (start, end) = ((START, range.start), (END, range.end));
        let name = [start, end].map(|(label, date)| {
            let date = match date {
                Some(date) => calendar.format(date, locale.patterns.full, locale),
                None => locale.label(nothing).to_owned(),
            };
            format!("{}: {date}", locale.label(label))
        });
        let text = |(label, date): (Label, Option<Date>)| match date {
            Some(date) => calendar.format(date, locale.patterns.date, locale),
            None => locale.label(label).to_owned(),
        };
        let words = match &self.setup.headline {
            Some(headline) => vec![headline.to_string()],
            None => vec![text(start), "-".to_owned(), text(end)],
        };
        let semantics = Semantics::role(Role::Status).label(name.join(", "));
        let line = Flow::new().spaced(HEADLINE_SPACE, 0.0);
        line.modifier(Modifier::new().semantics(semantics)).show(ui, |ui| {
            for word in words {
                let style = token::RANGE_SELECTION_HEADER_HEADLINE_FONT;
                Text::new(word).style(style).color(color).show(ui);
            }
        });
    }
}

fn calendar(ui: &mut Ui<'_>, days: Days, style: MonthStyle) {
    let modifier = Modifier::new().padding(Insets::horizontal(PADDING)).focus_group();
    Column::new().modifier(modifier).show(ui, |ui| {
        weekdays(ui, style.colors.weekday);
        LazyList::column(days.span.months()).state(days.list).show(ui, move |ui, index| {
            let (first, locale) = (days.span.first_day(index), ui.locale());
            ui.column(|ui| {
                Text::new(days.span.calendar.month_title(first, locale))
                    .style(token::RANGE_SELECTION_MONTH_SUBHEAD_FONT)
                    .color(style.colors.subhead)
                    .modifier(
                        Modifier::new()
                            .padding(SUBHEAD_PADDING)
                            .semantics(Semantics::role(Role::Heading)),
                    )
                    .show(ui);
                days.month(ui, index, style);
            });
        });
    });
}

pub(crate) fn draw_range(
    c: &mut Canvas<'_>,
    range: DateRange,
    [first, last]: [Date; 2],
    column: usize,
    color: Color,
) {
    let DateRange { start: Some(start), end: Some(end) } = range else { return };
    if start > last || end < first {
        return;
    }
    let (width, height) = (c.size().width, token::DATE_STATE_LAYER_HEIGHT);
    let cell = |date: Date| {
        let index = column + (date.days() - first.days()) as usize;
        (column_start(width, index % DAYS_IN_WEEK), index / DAYS_IN_WEEK)
    };
    let ((from, first_row), (to, last_row)) = (cell(start.max(first)), cell(end.min(last)));
    let from = from + if start < first { 0.0 } else { CELL / 2.0 };
    let to = to + if end > last { CELL } else { CELL / 2.0 };
    for row in first_row..=last_row {
        let from = if row == first_row { from } else { 0.0 };
        let to = if row == last_row { to } else { width };
        let (from, to) = if c.is_rtl() { (width - to, width - from) } else { (from, to) };
        let top = CELL * row as f32 + (CELL - height) / 2.0;
        c.fill_rect(Rect::new(from, top, to, top + height), &Brush::Solid(color));
    }
}
