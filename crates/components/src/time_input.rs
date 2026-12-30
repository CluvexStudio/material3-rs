use std::rc::Rc;

use material3_icons::{ACCESS_TIME, KEYBOARD, SWIPE_VERTICAL};
use material3_locale::{Label, Locale};
use material3_tokens::{TypeKey, time_input as token};
use material3_ui::{
    Align, Axis, Color, Column, Cross, Edit, EnterKey, Insets, Keyboard, Modifier, Role, Row,
    Semantics, Shape, Size, Stack, State, TextAlign, TextInput, Ui, Val, untracked,
};

use crate::icon_button::IconButton;
use crate::scroll_field::ScrollField;
use crate::text::{SELECTION_OPACITY, Text};
use crate::theme::Material;
use crate::time_picker::{Numbers, PERIODS_WIDTH, Picker, TimePickerMode, Unit, Word};

const FIELD: [Size; 2] = [
    Size::new(token::TIME_FIELD_CONTAINER_WIDTH, token::TIME_FIELD_CONTAINER_HEIGHT),
    Size::new(100.0, 120.0),
];
const PERIODS_START: [f32; 2] = [4.0, 8.0];
const PERIOD_GAP: [f32; 2] = [4.0, 8.0];
const FONT: [TypeKey; 2] = [token::TIME_FIELD_LABEL_TEXT_FONT, TypeKey::DisplayLarge];

const UNCONTAINED_HEIGHT: f32 = 136.0;
const UNCONTAINED_ITEM_HEIGHT: f32 = 60.0;
const SIDE_START: f32 = 4.0;
const SIDE_HEIGHT: f32 = 140.0;
const SIDE_BUTTON: f32 = 40.0;
const SIDE_GAP: f32 = 8.0;

const CARET_HEIGHT: f32 = 0.8;
const UNFOCUSED_BORDER: f32 = 1.0;
const HINT_TOP: f32 = 7.0;
const HINT_LINES: usize = 2;

const DIGITS: usize = 2;

impl Picker {
    pub fn without_clock(
        self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        mode: TimePickerMode,
        switch: Option<State<TimePickerMode>>,
    ) {
        let mut size = self.pick(FIELD);
        if switch.is_some() {
            size.height = UNCONTAINED_HEIGHT;
        }
        let style = ui.theme().style(self.pick(FONT));
        let start = if switch.is_some() { SIDE_START } else { self.pick(PERIODS_START) };
        Row::new().modifier(modifier).align(Cross::START).spaced(start).show(ui, |ui| {
            ui.direction(false, |ui| {
                Row::new().align(Cross::START).show(ui, |ui| {
                    for unit in Unit::BOTH {
                        if unit == Unit::Minute {
                            self.separator(ui, size.height, &style);
                        }
                        if mode == TimePickerMode::Scroll {
                            self.wheel(ui, unit, size, switch.is_some());
                        } else {
                            self.field(ui, unit, size);
                        }
                    }
                });
            });
            match switch {
                Some(switch) => self.side(ui, switch),
                None if self.hour_24 => {}
                None => {
                    let size = Size::new(self.pick(PERIODS_WIDTH), size.height);
                    self.periods(ui, Axis::Vertical, size, self.pick(PERIOD_GAP));
                }
            }
        });
    }

    fn wheel(self, ui: &mut Ui<'_>, unit: Unit, size: Size, uncontained: bool) {
        let locale = ui.locale();
        let (label, first, count) = match unit {
            Unit::Hour if self.hour_24 => (Label::TimePickerHourSelection, 0, 24),
            Unit::Hour => (Label::TimePickerHourSelection, 1, 12),
            Unit::Minute => (Label::TimePickerMinuteSelection, 0, 60),
        };
        let number = move |index: usize| index as u32 + first;
        let mut wheel =
            ScrollField::new(count, Val::new(move || (self.number(unit) - first) as usize))
                .label(locale.label(label))
                .text(move |index| two_digits(locale, number(index)))
                .description(move |index| self.describe(locale, unit, number(index)))
                .on_change(move |index| self.enter(unit, number(index)))
                .modifier(Modifier::new().size(size.width, size.height));
        if uncontained {
            wheel = wheel.item_height(UNCONTAINED_ITEM_HEIGHT);
        }
        wheel.show(ui);
    }

    fn side(self, ui: &mut Ui<'_>, mode: State<TimePickerMode>) {
        let modifier = Modifier::new().height(SIDE_HEIGHT);
        let top = if self.hour_24 { SIDE_HEIGHT - 48.0 - SIDE_GAP } else { 0.0 };
        let column = Column::new().modifier(modifier).align(Cross::CENTER);
        column.padding(Insets::new(0.0, top, 0.0, 0.0)).spaced(4.0).show(ui, |ui| {
            if !self.hour_24 {
                let width = [false, true].map(|pm| Word::new(ui, pm, true).button_width());
                let width = width[0].max(width[1]).max(SIDE_BUTTON);
                let size = Size::new(width, SIDE_BUTTON * 2.0 + SIDE_GAP);
                self.periods(ui, Axis::Vertical, size, SIDE_GAP);
            }
            mode_button(ui, mode, TimePickerMode::Scroll);
        });
    }

    fn field(self, ui: &mut Ui<'_>, unit: Unit, size: Size) {
        let numbers = Numbers::new(ui, self.pick(FONT), DIGITS);
        Column::new().modifier(Modifier::new().width(size.width)).show(ui, |ui| {
            ui.scope(move |ui| {
                if self.unit.get() == unit {
                    return self.input(ui, unit, size);
                }
                let interaction = ui.interaction();
                self.selector(ui, unit, size, &numbers, interaction, || ());
                ui.watch(move || {
                    if interaction.is_focus_visible() {
                        self.unit.set(unit);
                    }
                });
            });
            ui.scope(move |ui| self.hint(ui, unit));
        });
    }

    fn input(self, ui: &mut Ui<'_>, unit: Unit, size: Size) {
        let (theme, locale, colors) = (ui.theme(), ui.locale(), self.colors);
        let wrong = self.wrong[unit as usize];
        let interaction = ui.interaction();
        let text = ui.text_state("");
        let show = move |number| {
            text.set_text(two_digits(locale, number));
            text.select(0..0);
        };
        let first = untracked(|| wrong.get().unwrap_or_else(|| self.number(unit)));
        ui.effect((), move || {
            show(first);
            interaction.request_focus();
        });
        ui.on_change(
            move || self.number(unit),
            move |number| {
                let typed = text.with(read).unwrap_or(0);
                let time = self.time();
                if self.read(time, unit, typed) != Some(time) {
                    wrong.set(None);
                    show(number);
                }
            },
        );

        let pick = move |error: Color, focused: Color, other: Color| {
            Val::new(move || match wrong.get() {
                Some(_) => error,
                None if interaction.is_focused() => focused,
                None => other,
            })
        };
        let scheme = &theme.colors;
        let border = self.pick([scheme.outline, Color::TRANSPARENT]);
        let border = pick(scheme.error, colors.selected_time_border, border);
        let container = [colors.selected_time_container, colors.time_container];
        let container = pick(scheme.error_container, container[0], container[1]);
        let content =
            pick(scheme.error, colors.selected_time_content, colors.selected_time_content);
        let thickness = Val::new(move || {
            if interaction.is_focused() {
                token::TIME_FIELD_FOCUS_OUTLINE_WIDTH
            } else {
                UNFOCUSED_BORDER
            }
        });

        let shape = Shape::from(theme.corners(self.shape()));
        let label = locale.label(match unit {
            Unit::Hour => Label::TimePickerHourTextField,
            Unit::Minute => Label::TimePickerMinuteTextField,
        });
        let error = locale.label(self.error(unit));
        let semantics = Val::new(move || Semantics {
            label: Some(label.into()),
            error: wrong.get().map(|_| error.into()),
            ..Semantics::default()
        });
        let motion = theme.motion;
        let modifier = Modifier::new()
            .size(size.width, size.height)
            .semantics(semantics)
            .text_field()
            .background(ui.follow(container, motion.fast_effects), shape.clone())
            .border(
                ui.follow(thickness, motion.fast_spatial),
                ui.follow(border, motion.fast_effects),
                shape,
            );

        let mut input = TextInput::new(text, interaction);
        input.style = theme.style(self.pick(FONT));
        input.style.line_height = input.style.line_height.map(|height| height * CARET_HEIGHT);
        input.align = TextAlign::Center;
        input.color = content;
        input.caret_color = self.pick([scheme.primary, colors.selected_time_content]).into();
        input.selection_color = scheme.primary.with_alpha(SELECTION_OPACITY).into();
        input.handle_color = Some(scheme.primary.into());
        input.keyboard = Keyboard::Number;
        input.single_line = true;
        input.accept = Some(Rc::new(|text| read(text).is_some()));
        input.revise = Some(Rc::new(move |edit| {
            if text.with(|old| old.chars().count()) == DIGITS && edit.text.chars().count() > DIGITS
            {
                let typed = edit.text[edit.inserted.clone()].to_owned();
                *edit = Edit { inserted: 0..typed.len(), text: typed };
            }
            let Some(number) = read(&edit.text) else { return };
            let is_new = !edit.inserted.is_empty();
            edit.inserted.end = locale.number(&edit.text[..edit.inserted.end]).len();
            edit.text = locale.number(&edit.text);
            self.enter(unit, number);
            let is_whole = is_new && !self.hour_24 && (2..10).contains(&number);
            if edit.text.chars().count() == DIGITS || is_whole {
                self.go_on(unit);
            }
        }));
        if unit == Unit::Hour {
            input.enter_key = EnterKey::Next;
            input.on_submit = Some(Rc::new(move || self.go_on(unit)));
        }
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
            ui.text_input(Modifier::new().fill_width(), input);
        });
    }

    fn go_on(self, from: Unit) {
        if from == Unit::Hour && self.wrong[from as usize].peek().is_none() {
            self.unit.set(Unit::Minute);
        }
    }

    fn error(self, unit: Unit) -> Label {
        match unit {
            Unit::Hour if self.hour_24 => Label::TimePickerHourError24h,
            Unit::Hour => Label::TimePickerHourError,
            Unit::Minute => Label::TimePickerMinuteError,
        }
    }

    fn hint(self, ui: &mut Ui<'_>, unit: Unit) {
        let theme = ui.theme();
        let is_wrong = self.wrong[unit as usize].get().is_some();
        let (label, color, semantics) = if is_wrong {
            (self.error(unit), theme.colors.error, Semantics::role(Role::Status))
        } else if self.expressive {
            return;
        } else {
            let label = match unit {
                Unit::Hour => Label::TimePickerHour,
                Unit::Minute => Label::TimePickerMinute,
            };
            (label, theme.color(token::TIME_FIELD_SUPPORTING_TEXT_COLOR), Semantics::hidden())
        };
        let modifier = Modifier::new()
            .fill_width()
            .semantics(semantics)
            .padding(Insets::new(0.0, HINT_TOP, 0.0, 0.0));
        let text = ui.label(label).replace('–', "\u{2060}–\u{2060}");
        Text::new(text)
            .style(token::TIME_FIELD_SUPPORTING_TEXT_FONT)
            .color(color)
            .min_lines(HINT_LINES)
            .modifier(modifier)
            .show(ui);
    }
}

fn two_digits(locale: &Locale, number: u32) -> String {
    locale.number(format_args!("{number:0DIGITS$}"))
}

fn read(text: &str) -> Option<u32> {
    let mut digits = text.chars().map(Locale::digit);
    let number = digits.try_fold(0, |number, digit| Some(number * 10 + digit?));
    number.filter(|_| text.chars().count() <= DIGITS)
}

pub(crate) fn mode_button(ui: &mut Ui<'_>, mode: State<TimePickerMode>, other: TimePickerMode) {
    ui.scope(move |ui| {
        let input = TimePickerMode::Input;
        let (next, label, icon) = match other {
            _ if mode.get() != input => (input, Label::TimePickerToggleKeyboard, KEYBOARD.filled()),
            TimePickerMode::Scroll => {
                (other, Label::TimePickerToggleScroll, SWIPE_VERTICAL.filled())
            }
            _ => (other, Label::TimePickerToggleTouch, ACCESS_TIME.filled()),
        };
        let button = IconButton::standard(icon, ui.label(label)).on_click(move || mode.set(next));
        ui.with_color(ui.colors().on_surface_variant, |ui| button.tooltip().show(ui));
    });
}
