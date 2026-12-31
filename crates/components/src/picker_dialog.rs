use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::{TypeKey, date_picker_modal, dialog};
use material3_ui::{
    Align, Color, Column, Constraints, Insets, MeasureCx, Modifier, Row, Shape, Size, State, Ui,
    untracked,
};

use crate::button::Button;
use crate::date_picker::{CELL, DatePicker, DatePickerColors, DatePickerMode, Setup};
use crate::date_range_picker::{DateRange, DateRangePicker};
use crate::dialog::{Dialog, DialogColors, actions};
use crate::text::Text;
use crate::theme::Material;
use crate::time_input::mode_button;
use crate::time_picker::{TimePicker, TimePickerMode};

const DATE_BUTTONS_PADDING: Insets = Insets::new(0.0, 0.0, 6.0, 8.0);
const CALENDAR_WINDOW_HEIGHT: f32 = date_picker_modal::CONTAINER_HEIGHT - 2.0 * CELL;

const TITLE: u32 = 0;
const PICKER: u32 = 1;
const BUTTONS: u32 = 2;

const TITLE_TOP: f32 = 24.0;
const TITLE_SPACE: f32 = 20.0;
const BUTTON_SPACE: f32 = 8.0;
const BUTTON_HEIGHT: f32 = 48.0;

const SPACES: [[f32; 4]; 2] = [[24.0, TITLE_TOP, 0.0, 24.0], [12.0; 4]];
const WIDE_SPACES: [[f32; 4]; 2] = [[24.0, 16.0, 4.0, 8.0], [24.0, 12.0, 24.0, 12.0]];
const WINDOW: [Size; 2] = [Size::new(304.0, 560.0), Size::new(320.0, 504.0)];
const WIDE_WINDOW: [Size; 2] = [Size::new(532.0, 308.0), Size::new(548.0, 328.0)];

const WIDE_HEIGHT: f32 = 384.0;
const WIDE_LIFT: f32 = 16.0;

#[derive(Clone, Default)]
struct Frame {
    open: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    confirm: Option<Rc<str>>,
    cancel: Option<Rc<str>>,
    modifier: Modifier,
    shape: Option<Shape>,
}

impl Frame {
    fn new(open: bool) -> Self {
        Self { open, ..Self::default() }
    }

    fn dialog(&self, ui: &Ui<'_>, title: Rc<str>, container: Color) -> Dialog<'static> {
        let colors =
            DialogColors { container: container.into(), ..DialogColors::new(&ui.colors()) };
        let mut dialog =
            Dialog::new(self.open).title(title).colors(colors).modifier(self.modifier.clone());
        if let Some(f) = self.on_dismiss.clone() {
            dialog = dialog.on_dismiss(move || f());
        }
        match self.shape.clone() {
            Some(shape) => dialog.shape(shape),
            None => dialog,
        }
    }

    #[track_caller]
    fn draft<T: Copy + PartialEq + 'static>(&self, ui: &mut Ui<'_>, value: T) -> State<T> {
        let (draft, open) = (ui.remember(|| value), self.open);
        ui.effect(open, move || {
            if open {
                draft.set(value);
            }
        });
        draft
    }

    fn buttons(
        self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        valid: State<bool>,
        confirm: impl Fn() + 'static,
    ) {
        let confirm = Rc::new(confirm);
        ui.scope(move |ui| {
            let (confirm, on_dismiss) = (confirm.clone(), self.on_dismiss.clone());
            let close = move || on_dismiss.iter().for_each(|f| f());
            let label = |own: &Option<Rc<str>>, usual: Label| {
                own.clone().unwrap_or_else(|| ui.label(usual).into())
            };
            let cancel = Some(label(&self.cancel, Label::Cancel)).filter(|text| !text.is_empty());
            let cancel = cancel.map(|text| Button::text(text).on_click(close.clone()));
            let ok = Button::text(label(&self.confirm, Label::Ok)).enabled(valid.get());
            let ok = ok.on_click(move || {
                confirm();
                close();
            });
            actions(ui, modifier.clone(), cancel, Some(ok));
        });
    }
}

macro_rules! frame_setters {
    () => {
        /// Calls `f` when the dialog should close: after a click on one of its buttons or outside
        /// of it, or with the escape key or the back gesture.
        pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
            self.frame.on_dismiss = Some(Rc::new(f));
            self
        }

        /// Sets the label of the button that confirms. The default is "OK" in the current language.
        pub fn confirm(mut self, label: impl Into<Rc<str>>) -> Self {
            self.frame.confirm = Some(label.into());
            self
        }

        /// Sets the label of the button that cancels. An empty text removes the button.
        ///
        /// The default is "Cancel" in the current language.
        pub fn cancel(mut self, label: impl Into<Rc<str>>) -> Self {
            self.frame.cancel = Some(label.into());
            self
        }

        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.frame.modifier = self.frame.modifier.then(modifier);
            self
        }

        /// Sets the shape. By default it follows from the theme.
        pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
            self.frame.shape = Some(shape.into());
            self
        }
    };
}

#[derive(Clone)]
enum Dates {
    Day(DatePicker),
    Range(DateRangePicker),
}

impl Dates {
    fn setup(&mut self) -> &mut Setup {
        match self {
            Self::Day(picker) => &mut picker.setup,
            Self::Range(picker) => &mut picker.setup,
        }
    }

    fn title(&self) -> Label {
        match self {
            Self::Day(_) => Label::DatePickerTitle,
            Self::Range(_) => Label::DateRangePickerTitle,
        }
    }

    fn chosen(&self) -> DateRange {
        match self {
            Self::Day(picker) => DateRange { start: picker.date, end: None },
            Self::Range(picker) => picker.range,
        }
    }

    fn is_complete(&self, chosen: DateRange) -> bool {
        match self {
            Self::Day(_) => chosen.start.is_some(),
            Self::Range(_) => chosen.end.is_some(),
        }
    }

    fn change(&self, chosen: DateRange) {
        match self {
            Self::Day(picker) => picker.on_change.iter().for_each(|f| f(chosen.start)),
            Self::Range(picker) => picker.on_change.iter().for_each(|f| f(chosen)),
        }
    }

    fn show(&self, ui: &mut Ui<'_>, draft: State<DateRange>) {
        match self.clone() {
            Self::Day(picker) => DatePicker { date: draft.get().start, ..picker }
                .on_change(move |date| draft.set(DateRange { start: date, end: None }))
                .show(ui),
            Self::Range(picker) => DateRangePicker { range: draft.get(), ..picker }
                .on_change(move |range| draft.set(range))
                .show(ui),
        }
    }
}

/// A dialog with a [`DatePicker`] or a [`DateRangePicker`].
///
/// The `on_change` function of the picker runs only when the user confirms the choice. In windows
/// lower than 472 dp the picker starts with the text field, unless its mode is set or cannot be
/// switched.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (date, is_open) = (ui.remember(|| None), ui.remember(|| false));
/// Button::text("Choose a date").on_click(move || is_open.set(true)).show(ui);
/// let picker = DatePicker::new(date.get()).on_change(move |new| date.set(new));
/// DatePickerDialog::new(is_open.get(), picker).on_dismiss(move || is_open.set(false)).show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the dialog"]
pub struct DatePickerDialog {
    frame: Frame,
    dates: Dates,
}

impl DatePickerDialog {
    /// Creates a dialog in which one date is chosen. It is visible while `open` is `true`.
    pub fn new(open: bool, picker: DatePicker) -> Self {
        Self { frame: Frame::new(open), dates: Dates::Day(picker) }
    }

    /// Creates a dialog in which a range of dates is chosen. It is visible while `open` is `true`.
    pub fn range(open: bool, picker: DateRangePicker) -> Self {
        Self { frame: Frame::new(open), dates: Dates::Range(picker) }
    }

    frame_setters!();

    /// Adds the dialog to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.scope(move |ui| self.clone().build(ui)));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let Self { frame, mut dates } = self;
        let name = dates.title();
        let setup = dates.setup();
        setup.in_dialog = true;
        if setup.switchable && ui.window_size().height < CALENDAR_WINDOW_HEIGHT {
            setup.mode.get_or_insert(DatePickerMode::Input);
        }
        let title = setup.title.clone().filter(|title| !title.is_empty());
        let title = title.unwrap_or_else(|| ui.label(name).into());
        let colors = setup.colors.unwrap_or_else(|| DatePickerColors::new(&ui.colors()));

        let limit = Modifier::new().height_in(0.0, date_picker_modal::CONTAINER_HEIGHT);
        let dialog = frame.dialog(ui, title, colors.container).modifier(limit);
        dialog.max_width(date_picker_modal::CONTAINER_WIDTH).show_with(ui, |ui| {
            let draft = frame.draft(ui, dates.chosen());
            let dates = Rc::new(dates);
            Column::new().show(ui, |ui| {
                let mut modifier = Modifier::new().weight_loose(1.0);
                if let Dates::Day(_) = *dates {
                    modifier = modifier.vertical_scroll(ui.scroll_state());
                }
                let picker = dates.clone();
                ui.stack(modifier, |ui| ui.scope(move |ui| picker.show(ui, draft)));

                let picker = dates.clone();
                let valid = ui.derive(move || picker.is_complete(draft.get()));
                let modifier = Modifier::new().align(Align::TOP_END).padding(DATE_BUTTONS_PADDING);
                frame.buttons(ui, modifier, valid, move || dates.change(draft.peek()));
            });
        });
    }
}

/// A dialog with a [`TimePicker`].
///
/// The `on_change` function of the picker runs only when the user confirms the choice. If the
/// window is too small for the clock, the dialog shows text fields instead.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (time, is_open) = (ui.remember(|| Time::new(8, 30)), ui.remember(|| false));
/// Button::text("Set the alarm").on_click(move || is_open.set(true)).show(ui);
/// let picker = TimePicker::new(time).on_change(move |new| time.set(new));
/// TimePickerDialog::new(is_open.get(), picker).on_dismiss(move || is_open.set(false)).show(ui);
/// # }
/// ```
#[doc(alias = "VibrantTimePickerDialog")]
#[derive(Clone)]
#[must_use = "call `show` to add the dialog"]
pub struct TimePickerDialog {
    frame: Frame,
    picker: TimePicker,
    switchable: bool,
    title: Option<Rc<str>>,
    color: Option<Color>,
}

impl TimePickerDialog {
    /// Creates a dialog in which a time is chosen. It is visible while `open` is `true`.
    pub fn new(open: bool, picker: TimePicker) -> Self {
        Self { frame: Frame::new(open), picker, switchable: true, title: None, color: None }
    }

    frame_setters!();

    /// Sets whether there is a button that switches to typing and back. The default is `true`.
    #[doc(alias = "DisplayModeToggle")]
    pub fn switchable(mut self, switchable: bool) -> Self {
        self.switchable = switchable;
        self
    }

    /// Sets the title. The default is a text such as "Select time" in the current language.
    ///
    /// With [`TimePicker::expressive`] the title is only the name for screen readers.
    pub fn title(mut self, title: impl Into<Rc<str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the color of the container. By default it follows from the theme.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Adds the dialog to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.scope(move |ui| self.clone().build(ui)));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let Self { frame, picker, .. } = self;
        let (expressive, first) = (picker.expressive, picker.mode);
        let other = match first {
            TimePickerMode::Scroll => TimePickerMode::Scroll,
            _ => TimePickerMode::Clock,
        };
        let horizontal = place_for_clock(ui.window_size(), &picker);
        let fits = other == TimePickerMode::Scroll || horizontal.is_some();
        let mode = ui.key(first, |ui| ui.remember(|| first));
        let shown = if fits { mode.get() } else { TimePickerMode::Input };
        let switchable = self.switchable && fits;

        let title = self.title.unwrap_or_else(|| {
            let label = match shown {
                TimePickerMode::Clock => Label::TimePickerDialogTitle,
                TimePickerMode::Input => Label::TimeInputDialogTitle,
                TimePickerMode::Scroll => Label::TimeScrollDialogTitle,
            };
            ui.label(label).into()
        });
        let scheme = ui.colors();
        let color = self.color.unwrap_or_else(|| match expressive {
            false => scheme.get(dialog::CONTAINER_COLOR),
            true => scheme.surface_container,
        });

        let dialog = frame.dialog(ui, title.clone(), color).max_width(f32::INFINITY);
        dialog.show_with(ui, |ui| {
            let draft = frame.draft(ui, untracked(|| picker.time.get()));
            let valid = ui.remember(|| true);
            let is_wide = shown == TimePickerMode::Clock && horizontal == Some(true);
            let arrange =
                move |cx: &mut MeasureCx<'_>, c: Constraints| arrange(cx, c, is_wide, expressive);
            ui.layout(Modifier::new(), arrange, |ui| {
                let part = |id| Modifier::new().layout_id(id);
                if !expressive {
                    Text::new(title)
                        .style(TypeKey::LabelMedium)
                        .color(scheme.on_surface)
                        .modifier(part(TITLE).padding(Insets::new(0.0, 0.0, 0.0, TITLE_SPACE)))
                        .show(ui);
                }
                let on_change = picker.on_change.clone();
                let mut picker = picker.mode(shown).on_change(move |time| draft.set(time));
                (picker.time, picker.horizontal) = (draft.into(), horizontal);
                ui.stack(part(PICKER), |ui| {
                    picker.on_validity(move |now| valid.set(now)).show(ui);
                });
                Row::new().modifier(part(BUTTONS)).spaced(BUTTON_SPACE).show(ui, |ui| {
                    if switchable {
                        mode_button(ui, mode, other);
                    }
                    let confirm = move || on_change.iter().for_each(|f| f(draft.peek()));
                    frame.buttons(ui, Modifier::new().weight(1.0), valid, confirm);
                });
            });
        });
    }
}

fn place_for_clock(window: Size, picker: &TimePicker) -> Option<bool> {
    let horizontal = picker.horizontal.unwrap_or(window.width > window.height);
    [horizontal, !horizontal].into_iter().find(|horizontal| {
        let sizes = if *horizontal { WIDE_WINDOW } else { WINDOW };
        let least = sizes[picker.expressive as usize];
        window.width >= least.width && window.height >= least.height
    })
}

fn arrange(cx: &mut MeasureCx<'_>, c: Constraints, is_wide: bool, expressive: bool) -> Size {
    let [title, picker, buttons] = [TITLE, PICKER, BUTTONS].map(|id| cx.find(id));
    let (Some(picker), Some(buttons)) = (picker, buttons) else { return Size::ZERO };
    let spaces = if is_wide { WIDE_SPACES } else { SPACES };
    let [side, top, gap, bottom] = spaces[expressive as usize].map(|space| cx.round(space));

    let others = if expressive { top + gap + BUTTON_HEIGHT + bottom } else { 0.0 };
    let size = cx.measure(picker, c.loose().shrink(0.0, others));
    let width = c.constrain_width(size.width + 2.0 * side);
    let x = cx.round((width - size.width) / 2.0);
    let inner = Constraints { max_width: size.width, ..c.loose() };
    let title_height = title.map_or(0.0, |title| cx.measure(title, inner).height);
    let buttons_height = cx.measure(buttons, inner).height;

    let above = if is_wide { top } else { top + title_height };
    let needed = above + size.height + gap + buttons_height + bottom;
    let (mut height, mut lift) = (needed, 0.0);
    if is_wide && !expressive {
        height = c.max_height.min(WIDE_HEIGHT).max(needed);
        lift = if height.round() >= WIDE_HEIGHT { WIDE_LIFT } else { 0.0 };
    }

    if let Some(title) = title {
        cx.place_start(title, x, cx.round(TITLE_TOP), width);
    }
    cx.place(picker, x, cx.round(above + (height - needed) / 2.0));
    cx.place(buttons, x, cx.round(height - bottom - buttons_height - lift));
    Size::new(width, height)
}
