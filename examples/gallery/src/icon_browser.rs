use std::rc::Rc;

use material3::MaterialShape;
use material3::prelude::*;

use crate::code;
use crate::kit::{self, EDGE, badge};
use crate::style::Style;

pub fn show(ui: &mut Ui<'_>) {
    let text = ui.text_state("");
    let is_filled = ui.remember(|| false);
    let chosen = ui.remember(|| 0);
    let is_open = ui.remember(|| false);

    let wanted = text.with(|text| text.trim().to_lowercase());
    let found = ui.memo(wanted, |wanted| {
        let words: Vec<_> = wanted.split_whitespace().collect();
        let is_wanted = |name: &str| words.iter().all(|w| name.contains(w));
        let all = icons::ALL.iter().enumerate();
        let found = all.filter(|(_, (name, ..))| is_wanted(name));
        let mut found: Vec<_> = found.map(|(i, _)| i).collect();
        found.sort_by_key(|&i| starts_with_digit(icons::ALL[i].0));
        Rc::<[usize]>::from(found)
    });

    let edges = ui.safe_area();
    let top = Insets { bottom: 0.0, ..edges };
    Column::new().fill().padding(top).show(ui, |ui| {
        kit::title_bar(ui, "Icons", |ui| {
            Button::tonal("Filled")
                .toggle(is_filled.get(), move |on| is_filled.set(on))
                .show(ui);
        });
        ui.stack(Modifier::new().padding_xy(EDGE, 4.0), |ui| {
            kit::search_field(ui, text, "Search 4,304 icons");
        });
        let bottom = edges.bottom + EDGE;
        LazyList::column(found.len())
            .cells(material3::Cells::Size(76.0))
            .spaced(4.0)
            .padding(Insets::new(EDGE, 8.0, EDGE, bottom))
            .modifier(Modifier::new().weight(1.0).fill_width())
            .show(ui, move |ui, i| {
                let (name, plain) = icons::ALL[found[i]];
                let icon = if is_filled.get() { plain.filled() } else { plain };
                let index = found[i];
                let open = move || {
                    chosen.set(index);
                    is_open.set(true);
                };
                cell(ui, name, icon, open);
            });
    });

    BottomSheet::modal(is_open.get())
        .on_dismiss(move || is_open.set(false))
        .show(ui, |ui| details(ui, chosen.get()));
}

fn starts_with_digit(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_digit())
}

fn cell(
    ui: &mut Ui<'_>,
    name: &'static str,
    icon: IconData,
    on_click: impl Fn() + 'static,
) {
    let color = ui.colors().on_surface_variant;
    Surface::new()
        .modifier(Modifier::new().fill_width().height(84.0))
        .shape(20.0)
        .on_click(on_click)
        .show(ui, |ui| {
            let column = Column::new().fill().align(Cross::CENTER);
            column.arrange(Arrange::CENTER).padding(4.0).show(ui, |ui| {
                Icon::new(icon).size(30.0).show(ui);
                ui.space(Modifier::new().height(6.0));
                Text::new(name.replace('_', " "))
                    .style(TypeKey::LabelSmall)
                    .color(color)
                    .max_lines(1)
                    .overflow(material3::Overflow::Ellipsis)
                    .show(ui);
            });
        });
}

fn details(ui: &mut Ui<'_>, index: usize) {
    let style = Style::of(ui);
    let (name, plain) = icons::ALL[index];
    let underscore = if starts_with_digit(name) { "_" } else { "" };
    let constant = format!("{underscore}{}", name.to_uppercase());
    let edges = Insets::new(24.0, 0.0, 24.0, 24.0);
    Column::new().padding(edges).fill_width().spaced(16.0).show(ui, |ui| {
        Row::new().spaced(16.0).align(Cross::CENTER).show(ui, |ui| {
            let [aqua, _, violet, ..] = style.pastels;
            badge(ui, plain, MaterialShape::Cookie9Sided, aqua, 88.0);
            badge(ui, plain.filled(), MaterialShape::Clover4Leaf, violet, 88.0);
            Text::new(name.replace('_', " "))
                .style(TypeKey::TitleLargeEmphasized)
                .modifier(Modifier::new().weight(1.0))
                .show(ui);
        });
        let code = format!(
            "Icon::new(icons::{constant}).show(ui);\n\
             Icon::new(icons::{constant}.filled()).show(ui);"
        );
        code::show(ui, &code);
    });
}
