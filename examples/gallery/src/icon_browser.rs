use std::rc::Rc;

use material3::prelude::*;
use material3::{Anim, MaterialShape};

use crate::code;
use crate::kit::{self, EDGE, badge};
use crate::style::Style;

type Icons = &'static [(&'static str, IconData)];

const STYLES: [(&str, &str, Icons); 3] = [
    ("Rounded", "", &icons::ALL),
    ("Outlined", "outlined::", &icons::outlined::ALL),
    ("Sharp", "sharp::", &icons::sharp::ALL),
];

#[derive(Clone, Copy)]
struct Look {
    style: State<usize>,
    weight: State<f32>,
    is_filled: State<bool>,
    fill: Anim<f32>,
}

pub fn show(ui: &mut Ui<'_>) {
    let text = ui.text_state("");
    let is_filled = ui.remember(|| false);
    let motion = ui.theme().motion.default_effects;
    let look = Look {
        style: ui.remember(|| 0),
        weight: ui.remember(|| 400.0),
        is_filled,
        fill: ui.animate(is_filled.get() as u8 as f32, motion),
    };
    let chosen = ui.remember(|| 0);
    let is_open = ui.remember(|| false);

    let wanted = text.with(|text| text.trim().to_lowercase());
    let found = ui.memo(wanted, |wanted| {
        let words: Vec<_> = wanted.split_whitespace().collect();
        let is_wanted = |name: &str| words.iter().all(|w| name.contains(w));
        let all = icons::ALL.iter().enumerate();
        let found = all.filter(|(_, (name, _))| is_wanted(name));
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
        let margin = Insets::symmetric(EDGE, 4.0);
        let head = Column::new().padding(margin).spaced(8.0);
        head.show(ui, |ui| {
            kit::search_field(ui, text, "Search 4,304 icons");
            controls(ui, look);
        });
        let bottom = edges.bottom + EDGE;
        LazyList::column(found.len())
            .cells(material3::Cells::Size(76.0))
            .spaced(4.0)
            .padding(Insets::new(EDGE, 8.0, EDGE, bottom))
            .modifier(Modifier::new().weight(1.0).fill_width())
            .show(ui, move |ui, i| {
                let index = found[i];
                let open = move || {
                    chosen.set(index);
                    is_open.set(true);
                };
                cell(ui, look, index, open);
            });
    });

    BottomSheet::modal(is_open.get())
        .skip_partially_expanded()
        .on_dismiss(move || is_open.set(false))
        .show(ui, move |ui| details(ui, look, chosen.get()));
}

fn controls(ui: &mut Ui<'_>, look: Look) {
    let is_narrow = ui.window_class().width == WidthClass::Compact;
    let width = Modifier::new();
    let width = if is_narrow { width.fill_width() } else { width.width(240.0) };
    Flow::new().spaced(16.0, 0.0).show(ui, |ui| {
        let names = STYLES.iter().enumerate();
        ButtonGroup::connected()
            .items(names.map(|(i, (name, ..))| {
                Button::tonal(*name)
                    .selected(look.style.get() == i)
                    .on_click(move || look.style.set(i))
            }))
            .show(ui);
        Slider::new(look.weight)
            .label("Weight")
            .range(100.0..=700.0)
            .steps(5)
            .value_label(|weight| format!("{weight:.0}"))
            .modifier(width)
            .on_change(move |weight| look.weight.set(weight))
            .show(ui);
    });
}

fn starts_with_digit(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_digit())
}

fn cell(
    ui: &mut Ui<'_>,
    look: Look,
    index: usize,
    on_click: impl Fn() + 'static,
) {
    let color = ui.colors().on_surface_variant;
    let (name, icon) = STYLES[look.style.get()].2[index];
    Surface::new()
        .modifier(Modifier::new().fill_width().height(84.0))
        .shape(20.0)
        .on_click(on_click)
        .show(ui, |ui| {
            let column = Column::new().fill().align(Cross::CENTER);
            column.arrange(Arrange::CENTER).padding(4.0).show(ui, |ui| {
                let icon = Icon::new(icon).size(30.0);
                icon.weight(look.weight).fill(look.fill).show(ui);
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

fn details(ui: &mut Ui<'_>, look: Look, index: usize) {
    let [aqua, _, violet, ..] = Style::of(ui).pastels;
    let (_, module, all) = STYLES[look.style.get()];
    let (name, icon) = all[index];
    let icon = icon.weight(look.weight.get());
    let underscore = if starts_with_digit(name) { "_" } else { "" };
    let constant = format!("{underscore}{}", name.to_uppercase());
    let edges = Insets::new(24.0, 0.0, 24.0, 24.0);
    Column::new().padding(edges).fill_width().spaced(16.0).show(ui, |ui| {
        Row::new().spaced(16.0).align(Cross::CENTER).show(ui, |ui| {
            badge(ui, icon, MaterialShape::Cookie9Sided, aqua, 88.0);
            badge(ui, icon.filled(), MaterialShape::Clover4Leaf, violet, 88.0);
            Text::new(name.replace('_', " "))
                .style(TypeKey::TitleLargeEmphasized)
                .modifier(Modifier::new().weight(1.0))
                .show(ui);
        });
        controls(ui, look);
        let weight = match look.weight.get() {
            400.0 => String::new(),
            weight => format!(".weight({weight:?})"),
        };
        let fill = if look.is_filled.get() { ".filled()" } else { "" };
        let icon = format!("icons::{module}{constant}{weight}{fill}");
        code::show(ui, &format!("Icon::new({icon})\n    .show(ui);"));
    });
}
