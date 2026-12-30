use material3::prelude::*;

use crate::Gallery;
use crate::code;
use crate::kit::{self, EDGE, Entry, Tile, badge};
use crate::samples::{Component, GROUPS, Sample};
use crate::style::{Look, Style};

pub fn show(ui: &mut Ui<'_>, gallery: Gallery) {
    let component = gallery.component.get();
    let close = move || gallery.component.set(None);
    if ui.window_class().width >= WidthClass::Expanded {
        Row::new().fill().show(ui, |ui| {
            let side = Modifier::new().width(380.0).fill_height();
            ui.stack(side, |ui| list(ui, gallery));
            let index = component.unwrap_or(0);
            Stack::new().weight(1.0).show(ui, |ui| {
                ui.key(index, |ui| kit::appear(ui, |ui| page(ui, index, None)));
            });
        });
        return;
    }
    ui.on_back(component.is_some(), close);
    match component {
        Some(index) => ui.key(index, |ui| {
            let close: &dyn Fn(&mut Ui<'_>) = &|ui| {
                IconButton::tonal(icons::ARROW_BACK, "Back")
                    .on_click(close)
                    .show(ui);
            };
            kit::appear(ui, |ui| page(ui, index, Some(close)));
        }),
        None => list(ui, gallery),
    }
}

fn list(ui: &mut Ui<'_>, gallery: Gallery) {
    let text = ui.text_state("");
    let wanted = text.with(|text| text.trim().to_lowercase());
    let is_wanted = |component: &Component| {
        let Component { name, summary, .. } = component;
        let text = format!("{name} {summary}").to_lowercase();
        wanted.split_whitespace().all(|word| text.contains(word))
    };
    let mut first = 0;
    kit::page(ui, |ui| {
        kit::title_bar(ui, "Components", |_| {});
        let edges = Insets::new(EDGE, 4.0, EDGE, 0.0);
        Column::new().padding(edges).fill_width().show(ui, |ui| {
            kit::search_field(ui, text, "Search components");
            for (i, group) in GROUPS.iter().enumerate() {
                let all = group.components.iter().enumerate();
                let found: Vec<_> = all.filter(|(_, c)| is_wanted(c)).collect();
                let start = first;
                first += group.components.len();
                if found.is_empty() {
                    continue;
                }
                ui.key(group.name, |ui| {
                    kit::caption(ui, group.name);
                    entries(ui, gallery, i, start, &found);
                });
            }
        });
    });
}

fn entries(
    ui: &mut Ui<'_>,
    gallery: Gallery,
    group: usize,
    start: usize,
    found: &[(usize, &'static Component)],
) {
    let style = Style::of(ui);
    Column::new().spaced(3.0).show(ui, |ui| {
        for (row, &(i, component)) in found.iter().enumerate() {
            let index = start + i;
            ui.key(component.name, |ui| {
                Entry {
                    icon: component.icon,
                    shape: Component::shape(index),
                    tone: style.pastels[group % style.pastels.len()],
                    title: component.name,
                    summary: component.summary,
                }
                .show(
                    ui,
                    style.row(row, found.len()),
                    gallery.component.get() == Some(index),
                    move || gallery.component.set(Some(index)),
                );
            });
        }
    });
}

fn page(ui: &mut Ui<'_>, index: usize, back: Option<&dyn Fn(&mut Ui<'_>)>) {
    let (group, component) = Component::at(index);
    kit::page(ui, |ui| {
        let edges = Insets::symmetric(EDGE, 8.0);
        let column = Column::new().padding(edges).fill_width();
        column.spaced(12.0).show(ui, |ui| {
            if let Some(back) = back {
                back(ui);
            }
            header(ui, index, group, component);
            for sample in component.samples {
                ui.key(sample.title, |ui| card(ui, component, sample));
            }
        });
    });
}

fn header(ui: &mut Ui<'_>, index: usize, group: usize, component: &Component) {
    let style = Style::of(ui);
    let shape = Component::shape(index);
    let (tone, icon) = match style.look {
        Look::Bento => (style.stage, style.bright),
        _ => (style.pastels[group % style.pastels.len()], style.bright),
    };
    let width = Modifier::new().fill_width();
    let tile = Tile::new(tone).modifier(width).motif(shape, 190.0);
    tile.corners(Corners::new([36.0, 36.0, 36.0, 12.0])).show(ui, |ui| {
        let column = Column::new().fill_width();
        column.padding(Insets::all(20.0)).spaced(4.0).show(ui, |ui| {
            Row::new().fill_width().show(ui, |ui| {
                Text::new(format!("{:02}", index + 1))
                    .style(TypeKey::LabelLarge)
                    .color(tone.content.fade(0.7))
                    .modifier(Modifier::new().weight(1.0))
                    .show(ui);
                badge(ui, component.icon, shape, icon, 56.0);
            });
            ui.space(Modifier::new().height(16.0));
            Text::new(component.name).style(TypeKey::HeadlineLarge).show(ui);
            Text::new(component.summary)
                .color(tone.content.fade(0.85))
                .show(ui);
        });
    });
}

fn card(
    ui: &mut Ui<'_>,
    component: &'static Component,
    sample: &'static Sample,
) {
    let is_open = ui.remember(|| false);
    let motion = ui.theme().motion;
    let c = ui.colors();
    let width = Modifier::new().fill_width();
    let surface = Surface::new().modifier(width).color(c.surface_container_low);
    surface.shape(28.0).show(ui, |ui| {
        let edges = Insets::new(16.0, 8.0, 16.0, 16.0);
        let column = Column::new().padding(edges).fill_width();
        column.spaced(8.0).show(ui, |ui| {
            Row::new().fill_width().align(Cross::CENTER).show(ui, |ui| {
                Text::new(sample.title)
                    .style(TypeKey::TitleMediumEmphasized)
                    .modifier(Modifier::new().weight(1.0))
                    .show(ui);
                Button::text("Code")
                    .icon(icons::CODE)
                    .toggle(is_open.get(), move |on| is_open.set(on))
                    .show(ui);
            });
            live(ui, sample);
            let (enter, exit) = (motion.default_effects, motion.fast_effects);
            ui.presence(is_open.get(), enter, exit, |ui, progress| {
                ui.stack(Modifier::new().alpha(progress), |ui| {
                    code::show(ui, &component.code(sample));
                });
            });
        });
    });
}

fn live(ui: &mut Ui<'_>, sample: &Sample) {
    let c = ui.colors();
    let width = Modifier::new().fill_width();
    let Some(height) = sample.height else {
        let edges = width.padding(Insets::symmetric(0.0, 16.0));
        let flow = Flow::new().modifier(edges).spaced(12.0, 12.0).centered();
        return flow.show(ui, sample.show);
    };
    let screen = Modifier::new().width_in(0.0, 460.0).fill_width();
    Stack::new().modifier(width).align(Align::CENTER).show(ui, |ui| {
        Surface::new()
            .modifier(screen.height(height))
            .border(1.0, c.outline_variant)
            .shape(22.0)
            .show(ui, |ui| ui.with_safe_area(Insets::ZERO, sample.show));
    });
}
