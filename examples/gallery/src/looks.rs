use material3::MaterialShape;
use material3::locale;
use material3::prelude::*;

use crate::Gallery;
use crate::kit::{self, EDGE};
use crate::style::{ACCENTS, Accent, Look, Style};

const LANGUAGES: [(&str, &Locale); 6] = [
    ("English", &locale::EN),
    ("Deutsch", &locale::DE),
    ("Español", &locale::ES),
    ("日本語", &locale::JA),
    ("العربية", &locale::AR),
    ("فارسی", &locale::FA),
];

pub fn show(ui: &mut Ui<'_>, gallery: Gallery) {
    kit::page(ui, |ui| {
        kit::title_bar(ui, "Looks", |_| {});
        let edges = Insets::new(EDGE, 4.0, EDGE, 0.0);
        let column = Column::new().padding(edges).fill_width();
        column.spaced(3.0).show(ui, |ui| {
            section(ui, 0, "Design", |ui| {
                Row::new().spaced(10.0).show(ui, |ui| {
                    for look in Look::ALL {
                        ui.key(look.name(), |ui| preview(ui, gallery, look));
                    }
                });
            });
            section(ui, 1, "Theme", |ui| modes(ui, gallery));
            section(ui, 2, "Accent", |ui| {
                Flow::new().spaced(12.0, 12.0).show(ui, |ui| {
                    for accent in ACCENTS {
                        ui.key(accent.name, |ui| swatch(ui, gallery, accent));
                    }
                });
            });
            section(ui, 3, "Language", |ui| {
                Flow::new().spaced(8.0, 8.0).show(ui, |ui| {
                    for (name, locale) in LANGUAGES {
                        ui.key(name, |ui| {
                            Chip::filter(name, gallery.locale.get() == locale)
                                .on_change(move |_| gallery.locale.set(locale))
                                .show(ui);
                        });
                    }
                });
            });
        });
    });
}

#[track_caller]
fn section(
    ui: &mut Ui<'_>,
    index: usize,
    title: &'static str,
    content: impl FnOnce(&mut Ui<'_>),
) {
    ui.component(|ui| {
        let style = Style::of(ui);
        let card = style.card();
        Surface::new()
            .modifier(Modifier::new().fill_width())
            .color(card.container)
            .content_color(card.content)
            .shape(style.row(index, 4))
            .show(ui, |ui| {
                let column = Column::new().padding(16.0).fill_width();
                column.spaced(14.0).show(ui, |ui| {
                    Text::new(title)
                        .style(TypeKey::TitleMediumEmphasized)
                        .show(ui);
                    content(ui);
                });
            });
    });
}

fn modes(ui: &mut Ui<'_>, gallery: Gallery) {
    let modes = [
        (ThemeMode::System, icons::BRIGHTNESS_AUTO, "System"),
        (ThemeMode::Light, icons::LIGHT_MODE, "Light"),
        (ThemeMode::Dark, icons::DARK_MODE, "Dark"),
    ];
    ButtonGroup::connected()
        .items(modes.map(|(mode, icon, name)| {
            Button::outlined(name)
                .icon(icon)
                .selected(gallery.mode.get() == mode)
                .on_click(move || gallery.mode.set(mode))
        }))
        .show(ui);
}

fn swatch(ui: &mut Ui<'_>, gallery: Gallery, accent: Accent) {
    let is_chosen = gallery.accent.get() == accent;
    let shape = if is_chosen {
        MaterialShape::Cookie9Sided
    } else {
        MaterialShape::Circle
    };
    let color = match gallery.look.get() {
        Look::Bento => accent.bright,
        _ => accent.seed,
    };
    Tooltip::new(accent.name).show(ui, |ui| {
        Surface::new()
            .modifier(Modifier::new().square(52.0))
            .color(color)
            .content_color(accent.deep)
            .shape(shape.polygon().to_shape())
            .on_click(move || gallery.accent.set(accent))
            .show(ui, |ui| {
                Stack::new().align(Align::CENTER).show(ui, |ui| {
                    let alpha = if is_chosen { 1.0 } else { 0.0 };
                    Icon::new(icons::CHECK)
                        .label(accent.name)
                        .modifier(Modifier::new().alpha(alpha))
                        .show(ui);
                });
            });
    });
}

fn preview(ui: &mut Ui<'_>, gallery: Gallery, look: Look) {
    let c = ui.colors();
    let is_chosen = gallery.look.get() == look;
    let style = Style::new(look, gallery.accent.get(), c.is_dark());
    let motion = ui.theme().motion.fast_spatial;
    let radius = ui.animate(if is_chosen { 32.0 } else { 20.0 }, motion);
    let shape = Val::from(radius).map(Shape::rounded);
    let (width, line) =
        if is_chosen { (3.0, c.primary) } else { (1.0, c.outline_variant) };
    let column = Modifier::new().weight(1.0).width_in(0.0, 140.0);
    let column = Column::new().modifier(column).align(Cross::CENTER);
    column.spaced(8.0).show(ui, |ui| {
        let theme = style.theme();
        theme.show(ui, |ui| {
            Surface::new()
                .modifier(Modifier::new().fill_width().height(168.0))
                .border(width, line)
                .shape(shape)
                .on_click(move || gallery.look.set(look))
                .show(ui, |ui| {
                    let column = Column::new().fill().padding(12.0).spaced(6.0);
                    column.show(ui, |ui| sketch(ui, style));
                });
        });
        Text::new(look.name()).style(TypeKey::LabelLargeEmphasized).show(ui);
    });
}

fn sketch(ui: &mut Ui<'_>, style: Style) {
    let c = ui.colors();
    let bar = |color: Color, height: f32, radius: f32| {
        let bar = Modifier::new().fill_width().height(height);
        bar.background(color, radius)
    };
    let pair = |ui: &mut Ui<'_>, [start, end]: [Color; 2]| {
        Row::new().spaced(5.0).show(ui, |ui| {
            ui.space(bar(start, 30.0, 9.0).weight(1.0));
            ui.space(bar(end, 30.0, 9.0).weight(1.0));
        });
    };
    let hero = |ui: &mut Ui<'_>, shape: MaterialShape, size: f32| {
        let shape = shape.polygon().to_shape();
        let place = Modifier::new().fill_width().weight(1.0);
        Stack::new().modifier(place).align(Align::CENTER).show(ui, |ui| {
            let size = Modifier::new().square(size);
            ui.space(size.background(c.primary, shape));
        });
    };
    match style.look {
        Look::Bento => {
            ui.space(bar(style.stage.container, 34.0, 11.0));
            pair(ui, [style.bright.container, style.pastels[0].container]);
            pair(ui, [style.pastels[1].container, style.pastels[3].container]);
            ui.space(bar(style.pastels[2].container, 28.0, 9.0));
        }
        Look::Pixel => {
            hero(ui, MaterialShape::Cookie12Sided, 60.0);
            ui.space(bar(style.card().container, 24.0, 9.0));
            pair(ui, [style.card().container; 2]);
        }
        Look::Classic => {
            hero(ui, MaterialShape::Cookie9Sided, 68.0);
            pair(ui, [style.card().container; 2]);
            ui.space(bar(c.primary, 18.0, 9.0));
        }
    }
}
