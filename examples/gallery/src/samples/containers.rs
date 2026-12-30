use material3::prelude::*;

use crate::art::{NAMES, picture};

const TASKS: [&str; 3] = ["Buy a lamp", "Call the dentist", "Water the plants"];

pub fn card_styles(ui: &mut Ui<'_>) {
    let cards = [
        ("Filled", Card::filled()),
        ("Elevated", Card::elevated()),
        ("Outlined", Card::outlined()),
    ];
    for (name, card) in cards {
        ui.key(name, |ui| {
            card.modifier(Modifier::new().size(104.0, 88.0)).show(ui, |ui| {
                Stack::new().padding(16.0).show(ui, |ui| ui.text(name));
            });
        });
    }
}

pub fn card_picture(ui: &mut Ui<'_>) {
    let size = Modifier::new().width(280.0);
    Card::filled().modifier(size).on_click(|| {}).show(ui, |ui| {
        picture(ui, 2, Modifier::new().fill_width().height(150.0));
        Column::new().padding(16.0).spaced(4.0).show(ui, |ui| {
            Text::new("Sunset").style(TypeKey::TitleLarge).show(ui);
            ui.text("One subject, with its picture and text.");
        });
    });
}

pub fn list_items(ui: &mut Ui<'_>) {
    let is_on = ui.remember(|| true);
    Column::new().show(ui, |ui| {
        ListItem::new("Backup")
            .supporting("Every night, while the device is charging")
            .leading_icon(icons::CLOUD_UPLOAD)
            .trailing(move |ui| Switch::new(is_on.get()).show(ui))
            .toggle(is_on.get(), move |on| is_on.set(on))
            .show(ui);
        ListItem::new("Storage")
            .supporting("12 GB of 128 GB used")
            .leading_icon(icons::STORAGE)
            .trailing_icon(icons::CHEVRON_RIGHT)
            .on_click(|| {})
            .show(ui);
    });
}

pub fn list_segments(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| 0);
    Column::new().spaced(ListItem::SEGMENT_GAP).show(ui, |ui| {
        for (i, name) in NAMES.into_iter().take(4).enumerate() {
            ui.key(name, |ui| {
                ListItem::new(name)
                    .leading_icon(icons::LANDSCAPE)
                    .selected(chosen.get() == i)
                    .segment(i, 4)
                    .on_click(move || chosen.set(i))
                    .show(ui);
            });
        }
    });
}

pub fn list_swipe(ui: &mut Ui<'_>) {
    let tasks = ui.remember(|| TASKS.to_vec());
    if tasks.with(Vec::is_empty) {
        let restart = move || tasks.set(TASKS.to_vec());
        Button::text("Start again").on_click(restart).show(ui);
    }
    Column::new().spaced(ListItem::SEGMENT_GAP).show(ui, |ui| {
        for task in tasks.get() {
            let done = move || {
                tasks.update(|tasks| tasks.retain(|other| *other != task));
            };
            ui.key(task, |ui| {
                SwipeToDismiss::new()
                    .start_to_end(|ui| ui.space(Modifier::new().fill()), done)
                    .show(ui, |ui| {
                        ListItem::new(task)
                            .leading_icon(icons::TASK_ALT)
                            .show(ui);
                    });
            });
        }
    });
}

pub fn carousel_browse(ui: &mut Ui<'_>) {
    Carousel::multi_browse(NAMES.len(), 200.0)
        .spaced(8.0)
        .label("Landscapes")
        .modifier(Modifier::new().fill_width().height(200.0))
        .show(ui, |ui, item| {
            picture(ui, item.index, Modifier::new().fill());
        });
}

pub fn carousel_hero(ui: &mut Ui<'_>) {
    Carousel::hero(NAMES.len())
        .spaced(8.0)
        .label("Large landscapes")
        .modifier(Modifier::new().fill_width().height(200.0))
        .show(ui, |ui, item| {
            picture(ui, item.index, Modifier::new().fill());
        });
}

pub fn dialog(ui: &mut Ui<'_>) {
    let is_open = ui.remember(|| false);
    let close = move || is_open.set(false);
    Button::filled("Delete the album")
        .on_click(move || is_open.set(true))
        .show(ui);
    Dialog::new(is_open.get())
        .icon(icons::DELETE)
        .title("Delete this album?")
        .text("Its 24 photos stay in your library.")
        .confirm("Delete", close)
        .cancel("Keep", close)
        .on_dismiss(close)
        .show(ui);
}

pub fn sheet_modal(ui: &mut Ui<'_>) {
    let is_open = ui.remember(|| false);
    let close = move || is_open.set(false);
    Button::filled("Share").on_click(move || is_open.set(true)).show(ui);
    BottomSheet::modal(is_open.get()).on_dismiss(close).show(ui, |ui| {
        for (icon, name) in [
            (icons::LINK, "Copy the link"),
            (icons::MAIL, "Send as mail"),
            (icons::PRINT, "Print"),
        ] {
            ui.key(name, |ui| {
                ListItem::new(name).leading_icon(icon).on_click(close).show(ui);
            });
        }
    });
}

pub fn sheet_standard(ui: &mut Ui<'_>) {
    BottomSheet::standard(true)
        .peek_height(96.0)
        .over(|ui| picture(ui, 5, Modifier::new().fill()))
        .show(ui, |ui| {
            let edges = Insets::new(24.0, 0.0, 24.0, 24.0);
            Column::new().padding(edges).spaced(8.0).show(ui, |ui| {
                Text::new("Mist").style(TypeKey::TitleLarge).show(ui);
                ui.text("Pull the sheet up to read more about this place.");
            });
        });
}

pub fn menu(ui: &mut Ui<'_>) {
    let is_open = ui.remember(|| false);
    Stack::new().show(ui, |ui| {
        Button::tonal("Edit").on_click(move || is_open.set(true)).show(ui);
        Menu::new(is_open.get()).on_dismiss(move || is_open.set(false)).show(
            ui,
            |ui| {
                MenuItem::new("Undo").shortcut("Ctrl+Z").show(ui);
                MenuItem::new("Redo").shortcut("Ctrl+Y").show(ui);
                Divider::horizontal().show(ui);
                MenuItem::new("Settings").icon(icons::SETTINGS).show(ui);
            },
        );
    });
}

pub fn menu_groups(ui: &mut Ui<'_>) {
    let (is_open, order) = (ui.remember(|| false), ui.remember(|| 0));
    Stack::new().show(ui, |ui| {
        Button::tonal("Sort").on_click(move || is_open.set(true)).show(ui);
        Menu::grouped(is_open.get())
            .vibrant()
            .on_dismiss(move || is_open.set(false))
            .show(ui, |ui| {
                MenuGroup::new().label("Sort by").show(ui, |ui| {
                    for (i, name) in ["Name", "Date"].into_iter().enumerate() {
                        ui.key(name, |ui| {
                            MenuItem::new(name)
                                .selected(order.get() == i)
                                .selected_icon(icons::CHECK)
                                .on_click(move || order.set(i))
                                .show(ui);
                        });
                    }
                });
            });
    });
}

pub fn tooltip(ui: &mut Ui<'_>) {
    Tooltip::new("Add to favourites").show(ui, |ui| {
        IconButton::tonal(icons::FAVORITE, "Favourite").show(ui);
    });
    Tooltip::rich("Pages are saved as you write.")
        .title("Nothing to do")
        .action("Got it", || {})
        .show(ui, |ui| Button::tonal("Hold or hover").show(ui));
}

pub fn divider(ui: &mut Ui<'_>) {
    Column::new().spaced(12.0).show(ui, |ui| {
        ui.text("Above");
        Divider::horizontal().show(ui);
        ui.text("Below");
    });
}

pub fn list_hold(ui: &mut Ui<'_>) {
    let is_open = ui.remember(|| false);
    let open = move || is_open.set(true);
    ui.stack(Modifier::new().fill_width(), |ui| {
        ListItem::new("Press and hold")
            .supporting("Or click on it with the right button")
            .leading_icon(icons::DESCRIPTION)
            .on_long_click(open)
            .long_click_label("Show options")
            .show(ui);
        Menu::new(is_open.get()).on_dismiss(move || is_open.set(false)).show(
            ui,
            |ui| {
                MenuItem::new("Rename").icon(icons::EDIT).show(ui);
                MenuItem::new("Delete").icon(icons::DELETE).show(ui);
            },
        );
    });
}
