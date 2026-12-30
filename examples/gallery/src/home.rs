use material3::prelude::*;
use material3::{Brush, MaterialShape};

use crate::art::picture;
use crate::kit::{self, EDGE, Tile, badge};
use crate::samples::Component;
use crate::style::{Look, Style, Tone};
use crate::{Gallery, Tab};

const GAP: f32 = 8.0;
const ROW: f32 = 146.0;
const WIDE: f32 = 720.0;
const CELLS: [(usize, usize); 11] = [
    (2, 1),
    (1, 2),
    (1, 1),
    (1, 1),
    (2, 1),
    (1, 1),
    (1, 1),
    (2, 1),
    (1, 1),
    (1, 1),
    (2, 1),
];

pub fn show(ui: &mut Ui<'_>, gallery: Gallery) {
    kit::page(ui, |ui| match Style::of(ui).look {
        Look::Bento => bento(ui, gallery),
        Look::Pixel => pixel(ui, gallery),
        Look::Classic => classic(ui, gallery),
    });
}

#[track_caller]
fn mode_button(ui: &mut Ui<'_>, gallery: Gallery) {
    let (icon, name, mode) = if ui.colors().is_dark() {
        (icons::LIGHT_MODE, "Light", ThemeMode::Light)
    } else {
        (icons::DARK_MODE, "Dark", ThemeMode::Dark)
    };
    IconButton::tonal(icon, name)
        .on_click(move || gallery.mode.set(mode))
        .show(ui);
}

struct Preview {
    tone: Tone,
    motif: MaterialShape,
    title: &'static str,
    summary: &'static str,
}

fn bento(ui: &mut Ui<'_>, gallery: Gallery) {
    kit::title_bar(ui, "Material 3", |ui| mode_button(ui, gallery));
    let place = Modifier::new().padding(Insets::new(EDGE, 8.0, EDGE, 0.0));
    ui.stack(place, |ui| grid(ui, |ui| tiles(ui, gallery)));
}

fn tiles(ui: &mut Ui<'_>, gallery: Gallery) {
    let style = Style::of(ui);
    let [aqua, pink, violet, blue, coral] = style.pastels;

    let summary = Preview {
        tone: style.stage,
        motif: MaterialShape::Flower,
        title: "Components",
        summary: "Each one live, with its code",
    };
    let count = Component::all().count().to_string();
    link(ui, &count, icons::WIDGETS, summary, move || {
        gallery.tab.set(Tab::Components);
    });

    let buttons = Preview {
        tone: style.bright,
        motif: MaterialShape::Cookie4Sided,
        title: "Buttons",
        summary: "Five sizes",
    };
    preview(ui, "01", buttons, gallery.link("Buttons"), |ui| {
        Column::new().spaced(10.0).show(ui, |ui| {
            Button::filled("Follow").show(ui);
            likes(ui);
        });
    });

    let progress = Preview {
        tone: aqua,
        motif: MaterialShape::Clover4Leaf,
        title: "Progress",
        summary: "Plain and wavy",
    };
    preview(ui, "02", progress, gallery.link("Progress"), |ui| {
        LinearProgress::indeterminate().wavy().show(ui);
    });

    let switches = Preview {
        tone: pink,
        motif: MaterialShape::Gem,
        title: "Switches",
        summary: "On or off",
    };
    preview(ui, "03", switches, gallery.link("Switches"), switch);

    let sliders = Preview {
        tone: violet,
        motif: MaterialShape::Ghostish,
        title: "Sliders",
        summary: "Values that are easier to see",
    };
    preview(ui, "04", sliders, gallery.link("Sliders"), slider);

    let shapes = Preview {
        tone: blue,
        motif: MaterialShape::Sunny,
        title: "Shapes",
        summary: "35 that morph",
    };
    preview(ui, "05", shapes, gallery.link("Shapes"), |ui| {
        LoadingIndicator::new().show(ui);
    });

    let dates = Preview {
        tone: coral,
        motif: MaterialShape::Cookie9Sided,
        title: "Dates",
        summary: "84 languages",
    };
    let day = Date::today(0.0).day().to_string();
    preview(ui, "06", dates, gallery.link("Date pickers"), |ui| {
        Text::new(day).style(TypeKey::HeadlineLarge).show(ui);
    });

    Tile::new(style.card())
        .on_click(gallery.link("Carousels"))
        .show(ui, landscapes);

    let all_icons = Preview {
        tone: style.card(),
        motif: MaterialShape::SoftBurst,
        title: "Icons",
        summary: "4,304 of them",
    };
    let open = move || gallery.tab.set(Tab::Icons);
    preview(ui, "07", all_icons, open, |ui| {
        Row::new().spaced(6.0).show(ui, |ui| {
            Icon::new(icons::STAR.filled()).show(ui);
            Icon::new(icons::BOLT.filled()).show(ui);
            Icon::new(icons::MUSIC_NOTE.filled()).show(ui);
        });
    });

    let typography = Preview {
        tone: aqua,
        motif: MaterialShape::Puffy,
        title: "Type",
        summary: "30 styles",
    };
    preview(ui, "08", typography, gallery.link("Typography"), |ui| {
        Text::new("Aa").style(TypeKey::HeadlineLarge).show(ui);
    });

    let looks = Preview {
        tone: style.card(),
        motif: MaterialShape::Cookie12Sided,
        title: "Looks",
        summary: "Bento, Pixel, Classic",
    };
    link(ui, "09", icons::PALETTE, looks, move || gallery.tab.set(Tab::Looks));
}

#[track_caller]
fn link(
    ui: &mut Ui<'_>,
    number: &str,
    icon: IconData,
    preview: Preview,
    on_click: impl Fn() + 'static,
) {
    let Preview { tone, motif, .. } = preview;
    Tile::new(tone)
        .corners(Corners::new([36.0, 36.0, 36.0, 12.0]))
        .motif(motif, 180.0)
        .on_click(on_click)
        .show(ui, |ui| {
            let bright = Style::of(ui).bright;
            let head = |ui: &mut Ui<'_>| badge(ui, icon, motif, bright, 44.0);
            labelled(ui, number, preview, head, |_| {});
        });
}

#[track_caller]
fn preview(
    ui: &mut Ui<'_>,
    number: &str,
    preview: Preview,
    on_click: impl Fn() + 'static,
    live: impl FnOnce(&mut Ui<'_>),
) {
    Tile::new(preview.tone)
        .motif(preview.motif, 130.0)
        .on_click(on_click)
        .show(ui, |ui| labelled(ui, number, preview, |_| {}, live));
}

fn labelled(
    ui: &mut Ui<'_>,
    number: &str,
    Preview { tone, title, summary, .. }: Preview,
    head: impl FnOnce(&mut Ui<'_>),
    live: impl FnOnce(&mut Ui<'_>),
) {
    let ink = tone.content;
    let place = Modifier::new().fill().padding_xy(18.0, 14.0);
    Column::new().modifier(place).show(ui, |ui| {
        Row::new().fill_width().show(ui, |ui| {
            Text::new(number)
                .style(TypeKey::LabelMedium)
                .color(ink.fade(0.7))
                .modifier(Modifier::new().weight(1.0))
                .show(ui);
            head(ui);
        });
        let middle = Modifier::new().weight(1.0).fill_width();
        let middle = Stack::new().modifier(middle).align(Align::CENTER_START);
        let theme = Style::of(ui).tinted(&ui.theme(), ink);
        middle.show(ui, |ui| theme.show(ui, live));
        Text::new(title).style(TypeKey::TitleLargeEmphasized).show(ui);
        Text::new(summary)
            .style(TypeKey::BodySmall)
            .color(ink.fade(0.8))
            .max_lines(1)
            .show(ui);
    });
}

fn landscapes(ui: &mut Ui<'_>) {
    Stack::new().fill().align(Align::BOTTOM_START).show(ui, |ui| {
        picture(ui, 2, Modifier::new().fill());
        let edges = Modifier::new().padding_xy(18.0, 14.0);
        Column::new().modifier(edges).show(ui, |ui| {
            Text::new("Carousels")
                .style(TypeKey::TitleLargeEmphasized)
                .color(Color::WHITE)
                .show(ui);
            Text::new("Pictures that grow as they move in")
                .style(TypeKey::BodySmall)
                .color(Color::WHITE)
                .show(ui);
        });
    });
}

fn likes(ui: &mut Ui<'_>) {
    let likes = ui.remember(|| true);
    IconButton::tonal(icons::FAVORITE, "Like")
        .checked_icon(icons::FAVORITE.filled())
        .size(ButtonSize::Medium)
        .toggle(likes.get(), move |on| likes.set(on))
        .show(ui);
}

fn switch(ui: &mut Ui<'_>) {
    let is_on = ui.remember(|| true);
    Switch::new(is_on.get())
        .label("Example")
        .icon(is_on.get().then_some(icons::CHECK))
        .on_change(move |on| is_on.set(on))
        .show(ui);
}

fn slider(ui: &mut Ui<'_>) {
    let value = ui.remember(|| 0.62);
    Slider::new(value)
        .label("Example")
        .on_change(move |to| value.set(to))
        .show(ui);
}

#[track_caller]
fn grid(ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
    let place = |cx: &mut MeasureCx<'_>, c: Constraints| {
        let is_limited = c.max_width.is_finite();
        let width = if is_limited { c.max_width } else { WIDE };
        let columns = if width >= WIDE { 4 } else { 2 };
        let gaps = GAP * (columns - 1) as f32;
        let unit = ((width - gaps) / columns as f32).max(0.0);
        let mut rows: Vec<u8> = Vec::new();
        for (child, (across, down)) in CELLS.into_iter().enumerate() {
            let cells = |left: usize| ((1_u8 << across) - 1) << left;
            let is_free = |&(top, left): &(usize, usize)| {
                let rows = rows.iter().skip(top).take(down);
                rows.fold(0, |taken, row| taken | row) & cells(left) == 0
            };
            let places = (0..)
                .flat_map(|top| (0..=columns - across).map(move |i| (top, i)));
            let (top, left) =
                places.into_iter().find(is_free).unwrap_or((0, 0));
            rows.resize(rows.len().max(top + down), 0);
            rows[top..top + down].iter_mut().for_each(|r| *r |= cells(left));

            let length = |unit: f32, n: usize| (unit + GAP) * n as f32 - GAP;
            let size = Size::new(length(unit, across), length(ROW, down));
            cx.measure(child, Constraints::fixed(size));
            let x = left as f32 * (unit + GAP);
            cx.place_start(child, x, top as f32 * (ROW + GAP), width);
        }
        let height = (ROW + GAP) * rows.len() as f32 - GAP;
        Size::new(width, height)
    };
    ui.layout(Modifier::new().fill_width(), place, content);
}

fn pixel(ui: &mut Ui<'_>, gallery: Gallery) {
    let style = Style::of(ui);
    let c = ui.colors();
    let shown = ui.remember(|| (0_usize, 0_usize));
    let progress = ui.anim(1.0);
    let spring = ui.theme().motion.slow_spatial;
    let count = Component::all().count();
    let next = move || {
        let (_, now) = shown.peek();
        shown.set((now, (now + 1) % count));
        progress.snap_to(0.0);
        progress.animate_to(1.0, spring);
    };

    kit::title_bar(ui, "Material 3", |ui| mode_button(ui, gallery));
    let place = Modifier::new().padding(Insets::new(EDGE, 8.0, EDGE, 0.0));
    Column::new().modifier(place).spaced(3.0).show(ui, |ui| {
        let (from, to) = shown.get();
        let (_, component) = Component::at(to);
        let height = Modifier::new().height_in(room(ui), f32::INFINITY);
        let hero = Surface::new()
            .modifier(height.fill_width())
            .color(style.stage.container)
            .content_color(style.stage.content)
            .shape(44.0);
        hero.show(ui, |ui| {
            let column = Column::new().align(Cross::CENTER);
            let column = column.arrange(Arrange::CENTER).padding(20.0);
            column.show(ui, |ui| {
                let [from, to] =
                    [from, to].map(|i| Component::shape(i).polygon());
                let morph = ShapeMorph::new(from, to);
                let shape = Val::new(move || morph.shape(progress.get()));
                Surface::new()
                    .modifier(Modifier::new().square(208.0))
                    .color(c.primary)
                    .content_color(c.on_primary)
                    .shape(shape)
                    .on_click(next)
                    .show(ui, |ui| {
                        let middle = Stack::new().align(Align::CENTER);
                        middle.show(ui, |ui| {
                            Icon::new(component.icon)
                                .size(80.0)
                                .label("Another one")
                                .show(ui);
                        });
                    });
                ui.space(Modifier::new().height(20.0));
                Text::new(component.name)
                    .style(TypeKey::HeadlineMedium)
                    .show(ui);
                Text::new(component.summary)
                    .align(TextAlign::Center)
                    .color(style.stage.content.fade(0.78))
                    .show(ui);
                ui.space(Modifier::new().height(16.0));
                Button::filled("Open")
                    .on_click(move || gallery.open(component.name))
                    .show(ui);
            });
        });
        ui.space(Modifier::new().height(8.0));
        browse(ui, gallery, style.row(0, 2));
        Row::new().spaced(3.0).show(ui, |ui| {
            let half = Modifier::new().weight(1.0);
            let [start, end] = [
                Corners::new([6.0, 6.0, 6.0, 28.0]),
                Corners::new([6.0, 6.0, 28.0, 6.0]),
            ];
            fact(
                ui,
                half.clone(),
                start,
                icons::EMOJI_SYMBOLS,
                "Icons",
                "4,304",
            );
            fact(ui, half, end, icons::TRANSLATE, "Languages", "84");
        });
    });
}

fn classic(ui: &mut Ui<'_>, gallery: Gallery) {
    let c = *ui.colors();
    let gradient = move |size: Size| Brush::Linear {
        start: Point::ZERO,
        end: Point::new(size.width, size.height),
        stops: [(0.0, c.primary), (0.55, c.primary), (1.0, c.tertiary)].into(),
    };

    let blob = MaterialShape::Puffy.polygon().to_shape();
    ui.canvas(Modifier::new().fill_width().height(0.0), move |canvas| {
        let x = canvas.start(canvas.size().width - 24.0);
        let area =
            Rect::from_center_size(Point::new(x, 0.0), Size::square(300.0));
        canvas.within(area, |canvas| {
            let brush = gradient(canvas.size());
            canvas.fill_shape(&blob, &brush);
        });
    });
    kit::title_bar(ui, "Material 3", |ui| mode_button(ui, gallery));
    let place = Modifier::new().padding(Insets::new(EDGE, 8.0, EDGE, 0.0));
    Column::new().modifier(place).spaced(10.0).show(ui, |ui| {
        let height = Modifier::new().height_in(room(ui), f32::INFINITY);
        let hero = Column::new().modifier(height.fill_width()).spaced(20.0);
        let hero = hero.arrange(Arrange::CENTER).align(Cross::CENTER);
        hero.show(ui, |ui| {
            let cookie = MaterialShape::Cookie9Sided.polygon().to_shape();
            ui.stack(Modifier::new().square(240.0), |ui| {
                ui.canvas(Modifier::new().match_parent(), move |canvas| {
                    let brush = gradient(canvas.size());
                    canvas.fill_shape(&cookie, &brush);
                });
                Text::new("3")
                    .style(TypeKey::DisplayLarge)
                    .size(104.0)
                    .color(c.on_primary)
                    .modifier(Modifier::new().align(Align::CENTER))
                    .show(ui);
            });
            let count = Component::all().count();
            Text::new(format!("{count} components"))
                .style(TypeKey::HeadlineLarge)
                .show(ui);
        });
        Row::new().spaced(10.0).show(ui, |ui| {
            let half = Modifier::new().weight(1.0);
            let round = Corners::all(26.0);
            fact(
                ui,
                half.clone(),
                round,
                icons::EMOJI_SYMBOLS,
                "Icons",
                "4,304",
            );
            fact(ui, half, round, icons::TRANSLATE, "Languages", "84");
        });
        browse(ui, gallery, Corners::all(36.0));
    });
}

fn room(ui: &Ui<'_>) -> f32 {
    const REST: f32 = 246.0;
    let edges = ui.safe_area();
    (ui.window_size().height - edges.top - edges.bottom - REST).max(360.0)
}

#[track_caller]
fn browse(ui: &mut Ui<'_>, gallery: Gallery, corners: Corners) {
    let style = Style::of(ui);
    kit::Entry {
        icon: icons::WIDGETS,
        shape: MaterialShape::Cookie4Sided,
        tone: style.bright,
        title: "All components",
        summary: "Each one live, with its code",
    }
    .show(ui, corners, false, move || gallery.tab.set(Tab::Components));
}

#[track_caller]
fn fact(
    ui: &mut Ui<'_>,
    modifier: Modifier,
    corners: Corners,
    icon: IconData,
    name: &'static str,
    value: &'static str,
) {
    let style = Style::of(ui);
    let c = ui.colors();
    let tone = Tone::new(c.tertiary_container, c.on_tertiary_container);
    let card = style.card();
    let tile = Tile::new(card).corners(corners).modifier(modifier);
    tile.show(ui, |ui| {
        let row = Row::new().padding(14.0).spaced(12.0).align(Cross::CENTER);
        row.show(ui, |ui| {
            badge(ui, icon, MaterialShape::Cookie4Sided, tone, 40.0);
            Column::new().show(ui, |ui| {
                Text::new(name)
                    .style(TypeKey::LabelMedium)
                    .color(c.on_surface_variant)
                    .show(ui);
                Text::new(value).style(TypeKey::TitleLargeEmphasized).show(ui);
            });
        });
    });
}
