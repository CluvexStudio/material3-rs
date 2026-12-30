use material3::prelude::*;

pub fn checkbox(ui: &mut Ui<'_>) {
    let toppings = ui.remember(|| [true, false]);
    Column::new().show(ui, |ui| {
        for (i, name) in ["Olives", "Mushrooms"].into_iter().enumerate() {
            Row::new().align(Cross::CENTER).show(ui, |ui| {
                Checkbox::new(toppings.get()[i])
                    .label(name)
                    .on_change(move |on| {
                        toppings.update(|toppings| toppings[i] = on);
                    })
                    .show(ui);
                ui.text(name);
            });
        }
    });
}

pub fn checkbox_mixed(ui: &mut Ui<'_>) {
    let state = ui.remember(|| Toggle::Mixed);
    let next = move || match state.peek() {
        Toggle::Off => Toggle::Mixed,
        Toggle::Mixed => Toggle::On,
        Toggle::On => Toggle::Off,
    };
    Checkbox::new(state.get())
        .label("Some of them")
        .on_change(move |_| state.set(next()))
        .show(ui);
}

pub fn radio(ui: &mut Ui<'_>) {
    let size = ui.remember(|| 1);
    for (i, name) in ["Small", "Medium", "Large"].into_iter().enumerate() {
        Row::new().align(Cross::CENTER).show(ui, |ui| {
            RadioButton::new(size.get() == i)
                .label(name)
                .on_click(move || size.set(i))
                .show(ui);
            ui.text(name);
        });
    }
}

pub fn switch(ui: &mut Ui<'_>) {
    let is_on = ui.remember(|| true);
    Switch::new(is_on.get())
        .label("Wi-Fi")
        .on_change(move |on| is_on.set(on))
        .show(ui);
    let icon = if is_on.get() { icons::CHECK } else { icons::CLOSE };
    Switch::new(is_on.get())
        .label("With an icon")
        .icon(icon)
        .on_change(move |on| is_on.set(on))
        .show(ui);
    Switch::new(false).label("Disabled").enabled(false).show(ui);
}

pub fn chip_filter(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| [true, false, true]);
    for (i, name) in ["Vegan", "Spicy", "Quick"].into_iter().enumerate() {
        ui.key(name, |ui| {
            let is_on = chosen.get()[i];
            Chip::filter(name, is_on)
                .leading_icon(is_on.then_some(icons::CHECK))
                .on_change(move |on| {
                    chosen.update(|chosen| chosen[i] = on);
                })
                .show(ui);
        });
    }
}

pub fn chip_actions(ui: &mut Ui<'_>) {
    Chip::assist("Add to calendar").leading_icon(icons::EVENT).show(ui);
    Chip::suggestion("Sounds good!").show(ui);
    let is_there = ui.remember(|| true);
    if is_there.get() {
        Chip::input("Sara", false)
            .leading_icon(icons::PERSON)
            .trailing_icon(icons::CLOSE)
            .on_click(move || is_there.set(false))
            .show(ui);
    }
}

pub fn segmented(ui: &mut Ui<'_>) {
    let way = ui.remember(|| 0);
    let ways = [
        (icons::DIRECTIONS_WALK, "Walk"),
        (icons::DIRECTIONS_BUS, "Bus"),
        (icons::DIRECTIONS_BIKE, "Bike"),
    ];
    let segments = ways.into_iter().enumerate().map(|(i, (icon, name))| {
        Segment::new(name)
            .icon(icon)
            .selected(way.get() == i)
            .on_click(move || way.set(i))
    });
    SegmentedButton::new(segments).show(ui);
}

pub fn slider(ui: &mut Ui<'_>) {
    let brightness = ui.remember(|| 0.4);
    Slider::new(brightness)
        .label("Brightness")
        .on_change(move |value| brightness.set(value))
        .show(ui);
}

pub fn slider_steps(ui: &mut Ui<'_>) {
    let hours = ui.remember(|| 8.0);
    Slider::new(hours)
        .label("Hours of sleep")
        .range(0.0..=12.0)
        .steps(11)
        .value_label(|hours| format!("{hours:.0} h"))
        .on_change(move |value| hours.set(value))
        .show(ui);
}

pub fn slider_range(ui: &mut Ui<'_>) {
    let (from, to) = (ui.remember(|| 20.0), ui.remember(|| 65.0));
    RangeSlider::new(from, to)
        .label("Price")
        .range(0.0..=100.0)
        .value_label(|price| format!("€{price:.0}"))
        .on_change(move |low, high| {
            from.set(low);
            to.set(high);
        })
        .show(ui);
}

pub fn slider_vertical(ui: &mut Ui<'_>) {
    let levels = ui.remember(|| [0.3, 0.6, 0.8, 0.5]);
    for (i, name) in ["60", "250", "1k", "4k"].into_iter().enumerate() {
        ui.key(name, |ui| {
            Slider::new(Val::new(move || levels.get()[i]))
                .label(name)
                .vertical()
                .modifier(Modifier::new().height(180.0))
                .on_change(move |value| {
                    levels.update(|levels| levels[i] = value);
                })
                .show(ui);
        });
    }
}

pub fn slider_track(ui: &mut Ui<'_>) {
    let second = ui.remember(|| 16.0);
    Slider::new(second)
        .label("Voice message")
        .range(0.0..=40.0)
        .track_size(44.0)
        .track(|c, track| {
            for (part, is_active) in track.parts() {
                let color = track.color(is_active).into();
                let first = (part.start / 6.0).ceil() as usize;
                for i in first..(part.end / 6.0) as usize {
                    let at = 6.0 * i as f32 + 3.0;
                    let loudness = (at * 0.07).sin() * (at * 0.19).cos();
                    let size = Size::new(3.0, 6.0 + 38.0 * loudness.abs());
                    let middle = track.rect(at..at).center();
                    let bar = Rect::from_center_size(middle, size);
                    c.within(bar, |c| c.fill_shape(&Shape::PILL, &color));
                }
            }
        })
        .on_change(move |value| second.set(value))
        .show(ui);
}
