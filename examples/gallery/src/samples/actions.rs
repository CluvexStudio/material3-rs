use material3::prelude::*;

pub fn button_styles(ui: &mut Ui<'_>) {
    Button::filled("Filled").show(ui);
    Button::tonal("Tonal").show(ui);
    Button::elevated("Elevated").show(ui);
    Button::outlined("Outlined").show(ui);
    Button::text("Text").show(ui);
}

pub fn button_icons(ui: &mut Ui<'_>) {
    Button::filled("Save").icon(icons::SAVE).show(ui);
    Button::tonal("Next").trailing_icon(icons::ARROW_FORWARD).show(ui);
    Button::outlined("Blocked").icon(icons::BLOCK).enabled(false).show(ui);
}

pub fn button_sizes(ui: &mut Ui<'_>) {
    Button::filled("XS").size(ButtonSize::ExtraSmall).show(ui);
    Button::filled("S").size(ButtonSize::Small).show(ui);
    Button::filled("M").size(ButtonSize::Medium).show(ui);
    Button::filled("L").size(ButtonSize::Large).show(ui);
    Button::filled("XL").size(ButtonSize::ExtraLarge).show(ui);
}

pub fn button_toggle(ui: &mut Ui<'_>) {
    let follows = ui.remember(|| false);
    let name = if follows.get() { "Following" } else { "Follow" };
    Button::tonal(name)
        .toggle(follows.get(), move |on| follows.set(on))
        .show(ui);
    Button::outlined("Square").square().show(ui);
}

pub fn icon_button_styles(ui: &mut Ui<'_>) {
    IconButton::filled(icons::EDIT, "Edit").show(ui);
    IconButton::tonal(icons::EDIT, "Edit").show(ui);
    IconButton::outlined(icons::EDIT, "Edit").show(ui);
    IconButton::standard(icons::EDIT, "Edit").show(ui);
}

pub fn icon_button_toggle(ui: &mut Ui<'_>) {
    let likes = ui.remember(|| true);
    IconButton::tonal(icons::FAVORITE, "Like")
        .checked_icon(icons::FAVORITE.filled())
        .size(ButtonSize::Medium)
        .toggle(likes.get(), move |on| likes.set(on))
        .show(ui);
    let keeps = ui.remember(|| false);
    IconButton::filled(icons::BOOKMARK, "Keep")
        .checked_icon(icons::BOOKMARK.filled())
        .size(ButtonSize::Medium)
        .toggle(keeps.get(), move |on| keeps.set(on))
        .show(ui);
}

pub fn icon_button_widths(ui: &mut Ui<'_>) {
    let play = IconButton::filled(icons::PLAY_ARROW, "Play");
    play.width(IconButtonWidth::Narrow).show(ui);
    let play = IconButton::filled(icons::PLAY_ARROW, "Play");
    play.width(IconButtonWidth::Uniform).show(ui);
    let play = IconButton::filled(icons::PLAY_ARROW, "Play");
    play.width(IconButtonWidth::Wide).show(ui);
}

pub fn group_standard(ui: &mut Ui<'_>) {
    let is_playing = ui.remember(|| false);
    let (icon, name) = match is_playing.get() {
        true => (icons::PAUSE, "Pause"),
        false => (icons::PLAY_ARROW, "Play"),
    };
    ButtonGroup::new()
        .item(IconButton::tonal(icons::SKIP_PREVIOUS, "Previous"))
        .item(
            IconButton::filled(icon, name)
                .width(IconButtonWidth::Wide)
                .toggle(is_playing.get(), move |on| is_playing.set(on)),
        )
        .item(IconButton::tonal(icons::SKIP_NEXT, "Next"))
        .show(ui);
}

pub fn group_connected(ui: &mut Ui<'_>) {
    let period = ui.remember(|| 1);
    let names = ["Day", "Week", "Month"].into_iter().enumerate();
    ButtonGroup::connected()
        .items(names.map(|(i, name)| {
            Button::tonal(name)
                .selected(period.get() == i)
                .on_click(move || period.set(i))
        }))
        .show(ui);
}

pub fn group_several(ui: &mut Ui<'_>) {
    let styles = ui.remember(|| [true, false, false]);
    let all = [
        (icons::FORMAT_BOLD, "Bold"),
        (icons::FORMAT_ITALIC, "Italic"),
        (icons::FORMAT_UNDERLINED, "Underlined"),
    ];
    ButtonGroup::connected()
        .items(all.into_iter().enumerate().map(|(i, (icon, name))| {
            IconButton::tonal(icon, name).toggle(styles.get()[i], move |on| {
                styles.update(|styles| styles[i] = on);
            })
        }))
        .show(ui);
}

pub fn split_button(ui: &mut Ui<'_>) {
    SplitButton::filled("Send")
        .icon(icons::SEND)
        .menu(|ui| {
            MenuItem::new("Send later").icon(icons::SCHEDULE).show(ui);
            MenuItem::new("Save as draft").icon(icons::DRAFT).show(ui);
        })
        .show(ui);
}

pub fn split_button_styles(ui: &mut Ui<'_>) {
    let menu = |ui: &mut Ui<'_>| MenuItem::new("More").show(ui);
    SplitButton::tonal("Tonal").menu(menu).show(ui);
    SplitButton::elevated("Elevated").menu(menu).show(ui);
    SplitButton::outlined("Outlined").menu(menu).show(ui);
}

pub fn fab_sizes(ui: &mut Ui<'_>) {
    Fab::new(icons::EDIT, "Write").size(FabSize::Small).show(ui);
    Fab::new(icons::EDIT, "Write").show(ui);
    Fab::new(icons::EDIT, "Write").size(FabSize::Medium).show(ui);
    Fab::new(icons::EDIT, "Write").size(FabSize::Large).show(ui);
}

pub fn fab_extended(ui: &mut Ui<'_>) {
    let is_wide = ui.remember(|| true);
    ExtendedFab::new("Compose")
        .icon(icons::EDIT)
        .expanded(is_wide.get())
        .on_click(move || is_wide.toggle())
        .show(ui);
}

pub fn fab_menu(ui: &mut Ui<'_>) {
    let is_open = ui.remember(|| true);
    let menu = |ui: &mut Ui<'_>| {
        FabMenu::new(is_open.get(), icons::ADD, "New")
            .item(icons::DESCRIPTION, "Document", || {})
            .item(icons::MAIL, "Message", || {})
            .item(icons::CONTACTS, "Contact", || {})
            .on_change(move |open| is_open.set(open))
            .show(ui);
    };
    Scaffold::new().fab(menu).show(ui, |_| {});
}
