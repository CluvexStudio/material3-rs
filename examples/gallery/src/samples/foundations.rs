use material3::prelude::*;

pub fn color_roles(ui: &mut Ui<'_>) {
    let c = ui.colors();
    for (name, color, content) in [
        ("Primary", c.primary, c.on_primary),
        ("Its container", c.primary_container, c.on_primary_container),
        ("Secondary", c.secondary, c.on_secondary),
        ("Its container", c.secondary_container, c.on_secondary_container),
        ("Tertiary", c.tertiary, c.on_tertiary),
        ("Its container", c.tertiary_container, c.on_tertiary_container),
    ] {
        Surface::new()
            .modifier(Modifier::new().size(150.0, 72.0))
            .color(color)
            .content_color(content)
            .shape(16.0)
            .show(ui, |ui| {
                Stack::new().padding(12.0).show(ui, |ui| ui.text(name));
            });
    }
}

pub fn color_seed(ui: &mut Ui<'_>) {
    let is_dark = ui.colors().is_dark();
    for seed in [0x5646d6, 0x00897e, 0xc4326b, 0xb4690e] {
        ui.key(seed, |ui| {
            let colors = ColorScheme::from_seed(Color::rgb(seed), is_dark);
            Theme::new(colors).show(ui, |ui| {
                Button::filled("Button").show(ui);
                Switch::new(true).show(ui);
            });
        });
    }
}

pub fn type_scale(ui: &mut Ui<'_>) {
    Column::new().fill_width().spaced(8.0).show(ui, |ui| {
        for (name, style) in [
            ("Display", TypeKey::DisplaySmall),
            ("Headline", TypeKey::HeadlineSmallEmphasized),
            ("Title", TypeKey::TitleLarge),
            ("Body", TypeKey::BodyLarge),
            ("Label", TypeKey::LabelLargeEmphasized),
        ] {
            ui.key(name, |ui| Text::new(name).style(style).show(ui));
        }
    });
}

pub fn text_parts(ui: &mut Ui<'_>) {
    let color = ui.colors().primary;
    Text::new("Words can link to a page, stand out, or be a heart.")
        .link("link to a page", || open_url("https://docs.rs/material3"))
        .span(
            "stand out",
            SpanStyle { weight: Some(700.0), ..SpanStyle::default() },
        )
        .inline("heart", 18.0, 18.0, move |ui| {
            Icon::new(icons::FAVORITE.filled()).size(18.0).tint(color).show(ui);
        })
        .selectable()
        .show(ui);
}

pub fn text_auto_size(ui: &mut Ui<'_>) {
    let height = ui.remember(|| 56.0);
    Slider::new(height)
        .label("Height")
        .range(16.0..=120.0)
        .on_change(move |value| height.set(value))
        .show(ui);
    let size = Val::new(move || Size::new(f32::INFINITY, height.get()));
    Stack::new().modifier(Modifier::new().size_of(size)).show(ui, |ui| {
        Text::new("Expressive").auto_size(8.0..=112.0).max_lines(1).show(ui);
    });
}

pub fn shape_morph(ui: &mut Ui<'_>) {
    let shapes = ui.remember(|| (0, 14));
    let progress = ui.anim(1.0);
    let motion = ui.theme().motion.slow_spatial;
    let next = move || {
        let (_, now) = shapes.peek();
        shapes.set((now, (now + 1) % MaterialShape::ALL.len()));
        progress.snap_to(0.0);
        progress.animate_to(1.0, motion);
    };
    let (from, to) = shapes.get();
    let [from, to] = [from, to].map(|i| MaterialShape::ALL[i].polygon());
    let morph = ShapeMorph::new(from, to);
    Surface::new()
        .modifier(Modifier::new().square(180.0))
        .color(ui.colors().primary)
        .shape(Val::new(move || morph.shape(progress.get())))
        .on_click(next)
        .show(ui, |_| {});
}

pub fn shape_all(ui: &mut Ui<'_>) {
    let color = ui.colors().secondary_container;
    for shape in MaterialShape::ALL {
        ui.key(shape as u8, |ui| {
            let size = Modifier::new().square(48.0);
            ui.space(size.background(color, shape.polygon().to_shape()));
        });
    }
}

pub fn motion_springs(ui: &mut Ui<'_>) {
    let is_right = ui.remember(|| false);
    let motion = ui.theme().motion;
    let color = ui.colors().primary;
    for (name, spring) in [
        ("fast_spatial", motion.fast_spatial),
        ("default_spatial", motion.default_spatial),
        ("slow_spatial", motion.slow_spatial),
    ] {
        ui.key(name, |ui| {
            let part = ui.animate(is_right.get() as u8 as f32, spring);
            let line = Modifier::new().fill_width().height(24.0);
            ui.canvas(line, move |c| {
                let x = 12.0 + (c.size().width - 24.0) * part.get();
                let ball = Rect::new(x - 12.0, 0.0, x + 12.0, 24.0);
                c.within(ball, |c| c.fill_shape(&Shape::PILL, &color.into()));
            });
        });
    }
    Button::tonal("Move").on_click(move || is_right.toggle()).show(ui);
}

pub fn text_more(ui: &mut Ui<'_>) {
    const TEXT: &str = "A text can say how it was laid out: where each \
        line begins, how tall it is, and whether something is missing. This \
        one has a button as soon as it does not fit into two lines.";
    let is_open = ui.remember(|| false);
    let is_cut_off = ui.remember(|| false);
    Text::new(TEXT)
        .max_lines(if is_open.get() { 20 } else { 2 })
        .on_layout(move |text| is_cut_off.set(text.is_cut_off()))
        .show(ui);
    if is_open.get() || is_cut_off.get() {
        let name = if is_open.get() { "Less" } else { "More" };
        Button::text(name).on_click(move || is_open.toggle()).show(ui);
    }
}

pub fn icon_styles(ui: &mut Ui<'_>) {
    for (name, icon) in [
        ("Rounded", icons::CHAT),
        ("Outlined", icons::outlined::CHAT),
        ("Sharp", icons::sharp::CHAT),
    ] {
        let column = Column::new().align(Cross::CENTER).spaced(4.0);
        column.show(ui, |ui| {
            Icon::new(icon).size(48.0).show(ui);
            Text::new(name).style(TypeKey::LabelMedium).show(ui);
        });
    }
}

pub fn icon_weight(ui: &mut Ui<'_>) {
    let weight = ui.remember(|| 400.0);
    let all = [icons::HOME, icons::SEARCH, icons::MAIL, icons::SETTINGS];
    for (i, icon) in all.into_iter().enumerate() {
        ui.key(i, |ui| Icon::new(icon).size(48.0).weight(weight).show(ui));
    }
    Slider::new(weight)
        .label("Weight")
        .range(100.0..=700.0)
        .value_label(|weight| format!("{weight:.0}"))
        .on_change(move |value| weight.set(value))
        .show(ui);
}

pub fn icon_fill(ui: &mut Ui<'_>) {
    for icon in [icons::FAVORITE, icons::STAR, icons::BOOKMARK] {
        ui.key(icon, |ui| {
            let is_on = ui.remember(|| false);
            let motion = ui.theme().motion.slow_effects;
            let fill = ui.animate(is_on.get() as u8 as f32, motion);
            let icon = Icon::new(icon).size(40.0).fill(fill);
            IconButton::tonal(icons::FAVORITE, "Keep")
                .size(ButtonSize::Large)
                .toggle(is_on.get(), move |on| is_on.set(on))
                .show_with(ui, |ui| icon.show(ui));
        });
    }
}

pub fn icon_pictures(ui: &mut Ui<'_>) {
    let photo = crate::art::landscape(2);
    Button::tonal("In its own colours")
        .icon(IconSource::Picture(photo.clone()))
        .show(ui);
    Chip::input("Holidays", true)
        .leading_icon(IconSource::Picture(photo))
        .show(ui);
}

pub fn precise_pointer(ui: &mut Ui<'_>) {
    let is_precise = ui.remember(|| true);
    let row = Row::new().fill_width().spaced(12.0).align(Cross::CENTER);
    row.show(ui, |ui| {
        Switch::new(is_precise.get())
            .label("Sizes for a mouse")
            .on_change(move |on| is_precise.set(on))
            .show(ui);
        ui.text("Sizes for a mouse");
    });
    let theme = Theme::clone(&ui.theme()).precise_pointer(is_precise.get());
    theme.show(ui, |ui| {
        Button::filled("Save").icon(icons::SAVE).show(ui);
        Button::outlined("Share").icon(icons::SHARE).show(ui);
        Button::text("Cancel").show(ui);
    });
}
