use std::fmt::Display;

use material3_locale::{Label, Locale};
use material3_tokens::motion;
use material3_ui::{
    Edit, Insets, Interaction, Keyboard, Modifier, Row, Semantics, State, TextState, Ui, sleep,
};

use crate::calendar::Date;
use crate::date_picker::Days;
use crate::date_range_picker::DateRange;
use crate::text_field::{TextField, TextFieldColors};
use crate::theme::Material;

const PADDING: Insets = Insets::new(24.0, 10.0, 24.0, 12.0);
const SPACING: f32 = 8.0;
const FOCUS_DELAY: f64 = motion::DURATION_MEDIUM2 as f64 / 1000.0;
const LEFT_TO_RIGHT: char = '\u{2066}';

impl Days {
    pub fn input(
        self,
        ui: &mut Ui<'_>,
        labels: &'static [Label],
        colors: TextFieldColors,
        autofocus: bool,
    ) {
        let locale = ui.locale();
        ui.key((locale.tag, self.span.calendar), |ui| {
            let DateRange { start, end } = self.chosen();
            let typed = Typed {
                days: self,
                locale,
                texts: [start, end].map(|date| ui.text_state(self.write(locale, date))),
                edited: ui.remember(|| None),
            };
            ui.on_change(move || self.chosen(), move |chosen| typed.follow(chosen));
            ui.on_change(
                move || typed.range(),
                move |range| {
                    if typed.edited.peek().is_some() {
                        self.change(range);
                    }
                },
            );
            let interactions = [ui.interaction(), ui.interaction()];
            ui.launch((), move || async move {
                sleep(FOCUS_DELAY).await;
                if autofocus && !interactions.iter().any(|field| field.is_focused()) {
                    interactions[0].request_focus();
                }
            });
            Row::new().padding(PADDING).spaced(SPACING).show(ui, |ui| {
                for (index, label) in labels.iter().enumerate() {
                    typed.field(ui, index, *label, colors, interactions[index]);
                }
            });
        });
    }

    fn write(self, locale: &Locale, date: Option<Date>) -> String {
        date.map_or(String::new(), |date| self.span.calendar.format(date, &letters(locale), locale))
    }
}

fn letters(locale: &Locale) -> String {
    locale.patterns.numeric.chars().filter(char::is_ascii_alphabetic).collect()
}

#[derive(Clone, Copy)]
struct Typed {
    days: Days,
    locale: &'static Locale,
    texts: [TextState; 2],
    edited: State<Option<usize>>,
}

impl Typed {
    fn read(self) -> [Result<Option<Date>, String>; 2] {
        let mut read = self.texts.map(|text| text.with(|text| self.parse(text)));
        if let ([Ok(Some(start)), Ok(Some(end))], Some(edited)) = (&read, self.edited.get())
            && start > end
        {
            let message = self.locale.label(Label::DateRangeInputInvalidRangeInput);
            read[edited] = Err(message.to_owned());
        }
        read
    }

    fn parse(self, text: &str) -> Result<Option<Date>, String> {
        let (days, locale, letters) = (self.days, self.locale, letters(self.locale));
        if text.chars().count() < letters.len() {
            return Ok(None);
        }
        let wrong = |label, values: &[&dyn Display]| Err(locale.format(label, values));
        let Some(date) = days.span.calendar.parse(text, &letters, locale) else {
            return wrong(Label::DateInputInvalidForPattern, &[&hint(locale)]);
        };
        if !days.span.contains(date) {
            let years = [days.span.first_year, days.span.last_year].map(|y| locale.number(y));
            return wrong(Label::DateInputInvalidYearRange, &[&years[0], &years[1]]);
        }
        if !days.is_selectable(date) {
            let date = days.span.calendar.format(date, locale.patterns.date, locale);
            return wrong(Label::DateInputInvalidNotAllowed, &[&date]);
        }
        Ok(Some(date))
    }

    fn range(self) -> DateRange {
        let [start, end] = self.read().map(|date| date.ok().flatten());
        DateRange { start, end: end.filter(|_| start.is_some()) }
    }

    fn follow(self, chosen: DateRange) {
        if chosen != self.range() {
            self.edited.set(None);
            for (text, date) in self.texts.into_iter().zip([chosen.start, chosen.end]) {
                text.set_text(self.days.write(self.locale, date));
            }
        }
    }

    fn field(
        self,
        ui: &mut Ui<'_>,
        index: usize,
        label: Label,
        colors: TextFieldColors,
        interaction: Interaction,
    ) {
        let locale = self.locale;
        let error = ui.derive(move || self.read()[index].clone().err());
        ui.scope(move |ui| {
            let (error, label, hint) = (error.get(), locale.label(label), hint(locale));
            let mut semantics = Semantics::default().label(format!("{label}, {hint}"));
            semantics.error = error.as_deref().map(Into::into);
            let start = if ui.is_rtl() { LEFT_TO_RIGHT.to_string() } else { String::new() };
            let pattern = locale.patterns.numeric.replace(|c: char| c.is_ascii_alphabetic(), "#");
            TextField::outlined(self.texts[index])
                .label(label)
                .placeholder(hint)
                .error(error.is_some())
                .supporting(error.unwrap_or_default())
                .single_line()
                .keyboard(Keyboard::Number)
                .pattern(start + &pattern)
                .revise(move |edit| tidy(edit, locale))
                .accept(move |text| {
                    let fits = text.chars().count() <= letters(locale).len();
                    if fits {
                        self.edited.set(Some(index));
                    }
                    fits
                })
                .colors(colors)
                .interaction(interaction)
                .modifier(Modifier::new().weight(1.0).semantics(semantics))
                .show(ui);
        });
    }
}

fn hint(locale: &Locale) -> String {
    locale.patterns.numeric.to_uppercase()
}

fn tidy(edit: &mut Edit, locale: &Locale) {
    let letters = letters(locale).into_bytes();
    let begins = |at: usize| {
        letters.get(at).is_some_and(|c| *c != b'y' && (at == 0 || letters[at - 1] != *c))
    };
    let mut digits: Vec<char> = edit.text[..edit.inserted.start].chars().collect();
    for c in edit.text[edit.inserted.clone()].chars() {
        if let Some(digit) = Locale::digit(c) {
            digits.push(locale.digits[digit as usize]);
        } else if let Some(last) = digits.len().checked_sub(1)
            && begins(last)
            && !c.is_alphabetic()
        {
            digits.insert(last, locale.digits[0]);
        }
    }
    let text: String = digits.into_iter().collect();
    let end = text.len();
    edit.text = text + &edit.text[edit.inserted.end..];
    edit.inserted.end = end;
}
