use material3::prelude::*;

const FRUITS: [&str; 6] =
    ["Apple", "Apricot", "Cherry", "Fig", "Mango", "Pomegranate"];

pub fn field_filled(ui: &mut Ui<'_>) {
    let name = ui.text_state("");
    TextField::filled(name)
        .label("Name")
        .leading_icon(icons::PERSON)
        .single_line()
        .show(ui);
}

pub fn field_outlined(ui: &mut Ui<'_>) {
    let note = ui.text_state("");
    TextField::outlined(note)
        .label("Note")
        .placeholder("What is on your mind?")
        .lines(3, 6)
        .show(ui);
}

pub fn field_error(ui: &mut Ui<'_>) {
    let mail = ui.text_state("sara.example.org");
    let is_wrong = mail.with(|text| !text.contains('@'));
    let hint = if is_wrong { "There is no @ in it" } else { "Looks good" };
    TextField::filled(mail)
        .label("Email")
        .keyboard(Keyboard::Email)
        .error(is_wrong)
        .supporting(hint)
        .single_line()
        .show(ui);
}

pub fn field_secure(ui: &mut Ui<'_>) {
    let password = ui.text_state("correct horse");
    TextField::outlined(password)
        .label("Password")
        .leading_icon(icons::LOCK)
        .secure()
        .show(ui);
}

pub fn dropdown(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| 1);
    Dropdown::new(&FRUITS, chosen.get())
        .label("Fruit")
        .on_select(move |i| chosen.set(i))
        .show(ui);
}

pub fn dropdown_editable(ui: &mut Ui<'_>) {
    let typed = ui.text_state("");
    Dropdown::editable(&FRUITS, typed)
        .outlined()
        .label("Search fruits")
        .show(ui);
}

pub fn search_bar(ui: &mut Ui<'_>) {
    let (text, is_open) = (ui.text_state(""), ui.remember(|| false));
    SearchBar::new(text, is_open).placeholder("Search fruits").show(
        ui,
        move |ui| {
            let wanted = text.with(str::to_lowercase);
            let fruits = FRUITS.into_iter();
            for name in fruits.filter(|f| f.to_lowercase().contains(&wanted)) {
                ui.key(name, |ui| {
                    ListItem::new(name)
                        .on_click(move || {
                            text.set_text(name);
                            is_open.set(false);
                        })
                        .show(ui);
                });
            }
        },
    );
}

pub fn date_picker(ui: &mut Ui<'_>) {
    let today = Date::today(0.0);
    let date = ui.remember(|| Some(today));
    DatePicker::new(date.get())
        .today(today)
        .on_change(move |day| date.set(day))
        .show(ui);
}

pub fn date_dialog(ui: &mut Ui<'_>) {
    let today = Date::today(0.0);
    let (date, is_open) = (ui.remember(|| today), ui.remember(|| false));
    Button::tonal(Calendar::Gregorian.format(
        date.get(),
        "d MMMM y",
        ui.locale(),
    ))
    .icon(icons::CALENDAR_TODAY)
    .on_click(move || is_open.set(true))
    .show(ui);
    let picker = DatePicker::new(Some(date.get()))
        .today(today)
        .on_change(move |day| day.into_iter().for_each(|day| date.set(day)));
    DatePickerDialog::new(is_open.get(), picker)
        .on_dismiss(move || is_open.set(false))
        .show(ui);
}

pub fn date_range(ui: &mut Ui<'_>) {
    let today = Date::today(0.0);
    let days = ui.remember(|| DateRange::new(today, today.plus_days(6)));
    DateRangePicker::new(days.get())
        .today(today)
        .on_change(move |range| days.set(range))
        .modifier(Modifier::new().height(420.0))
        .show(ui);
}

pub fn time_picker(ui: &mut Ui<'_>) {
    let time = ui.remember(|| Time::new(10, 30));
    TimePicker::new(time)
        .expressive()
        .on_change(move |to| time.set(to))
        .show(ui);
}

pub fn time_wheels(ui: &mut Ui<'_>) {
    let time = ui.remember(|| Time::new(18, 45));
    TimePicker::new(time)
        .mode(TimePickerMode::Scroll)
        .expressive()
        .on_change(move |to| time.set(to))
        .show(ui);
}

pub fn field_display(ui: &mut Ui<'_>) {
    let amount = ui.text_state("1250000");
    let digits = amount.text();
    TextField::outlined(amount)
        .label("Amount")
        .keyboard(Keyboard::Number)
        .accept(|text| text.chars().all(|c| c.is_ascii_digit()))
        .display(|shown| {
            let count = shown.len();
            for at in (1..count).rev().filter(|at| (count - at) % 3 == 0) {
                shown.insert(at, ",");
            }
            if count > 0 {
                shown.push_str(" €");
            }
        })
        .supporting(format!("The text itself is {digits}"))
        .single_line()
        .show(ui);
}
