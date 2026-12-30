use material3::prelude::*;

pub fn snackbar(ui: &mut Ui<'_>) {
    let messages = ui.snackbars();
    Button::tonal("Say something")
        .on_click(move || messages.show("Saved to your library"))
        .show(ui);
    Button::outlined("Delete a message")
        .on_click(move || {
            let undo = move || messages.show("It is back");
            messages
                .show(Snackbar::new("Message deleted").action("Undo", undo));
        })
        .show(ui);
}

pub fn badge(ui: &mut Ui<'_>) {
    Badge::dot().show_on(ui, |ui| Icon::new(icons::MAIL).show(ui));
    Badge::new("7").show_on(ui, |ui| Icon::new(icons::CHAT).show(ui));
    Badge::new("999+")
        .show_on(ui, |ui| Icon::new(icons::NOTIFICATIONS).show(ui));
}

pub fn progress_known(ui: &mut Ui<'_>) {
    let goal = ui.remember(|| 0.4);
    let progress = ui.animate(goal.get(), LinearProgress::MOTION);
    let width = Modifier::new().fill_width();
    LinearProgress::new(progress).modifier(width.clone()).show(ui);
    LinearProgress::new(progress).wavy().modifier(width).show(ui);
    CircularProgress::new(progress).show(ui);
    CircularProgress::new(progress).wavy().show(ui);
    IconButton::tonal(icons::ADD, "More")
        .on_click(move || goal.set((goal.peek() + 0.2) % 1.2))
        .show(ui);
}

pub fn progress_unknown(ui: &mut Ui<'_>) {
    let width = Modifier::new().fill_width();
    LinearProgress::indeterminate().modifier(width.clone()).show(ui);
    LinearProgress::indeterminate().wavy().modifier(width).show(ui);
    CircularProgress::indeterminate().show(ui);
    CircularProgress::indeterminate().wavy().show(ui);
}

pub fn loading(ui: &mut Ui<'_>) {
    LoadingIndicator::new().show(ui);
    LoadingIndicator::new().contained().show(ui);
}

pub fn loading_shapes(ui: &mut Ui<'_>) {
    LoadingIndicator::new()
        .shapes([
            MaterialShape::Heart,
            MaterialShape::Flower,
            MaterialShape::Cookie9Sided,
        ])
        .color(ui.colors().tertiary)
        .show(ui);
}

pub fn pull_to_refresh(ui: &mut Ui<'_>) {
    let (is_loading, count) = (ui.remember(|| false), ui.remember(|| 20));
    ui.launch(is_loading.get(), move || async move {
        if is_loading.peek() {
            sleep(2.0).await;
            count.set(count.peek() + 1);
            is_loading.set(false);
        }
    });
    PullToRefresh::new(is_loading.get())
        .on_refresh(move || is_loading.set(true))
        .show(ui, |ui| {
            let (count, fill) = (count.get(), Modifier::new().fill());
            LazyList::column(count).modifier(fill).show(ui, move |ui, i| {
                ListItem::new(format!("Message {}", count - i))
                    .leading_icon(icons::MAIL)
                    .show(ui);
            });
        });
}
