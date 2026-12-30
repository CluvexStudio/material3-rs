use std::rc::Rc;

use material3::prelude::*;
use material3::{Affine, MaterialShape};

use crate::style::{Style, Tone};

pub const EDGE: f32 = 16.0;

#[must_use]
pub struct Tile {
    tone: Tone,
    corners: Corners,
    motif: Option<(MaterialShape, f32)>,
    modifier: Modifier,
    on_click: Option<Rc<dyn Fn()>>,
}

impl Tile {
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            corners: Corners::all(30.0),
            motif: None,
            modifier: Modifier::new(),
            on_click: None,
        }
    }

    pub fn corners(mut self, corners: Corners) -> Self {
        self.corners = corners;
        self
    }

    pub fn motif(mut self, shape: MaterialShape, size: f32) -> Self {
        self.motif = Some((shape, size));
        self
    }

    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = modifier;
        self
    }

    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let touch = ui.interaction();
            let size = move || if touch.is_pressed() { 0.97 } else { 1.0 };
            let motion = ui.theme().motion.fast_spatial;
            let size = ui.follow(Val::new(size), motion);
            let layer = Val::new(move || Layer::scale(size.get()));
            let mut surface = Surface::new()
                .modifier(self.modifier.layer(layer))
                .color(self.tone.container)
                .content_color(self.tone.content)
                .shape(self.corners)
                .interaction(touch);
            if let Some(on_click) = self.on_click {
                surface = surface
                    .on_click(move || on_click())
                    .semantics(Semantics::role(Role::Button));
            }
            surface.show(ui, |ui| {
                Stack::new().stretch().show(ui, |ui| {
                    if let Some((shape, size)) = self.motif {
                        motif(ui, shape, size, self.tone.content.fade(0.12));
                    }
                    content(ui);
                });
            });
        });
    }
}

fn motif(ui: &mut Ui<'_>, shape: MaterialShape, size: f32, color: Color) {
    let shape = shape.polygon().to_shape();
    ui.canvas(Modifier::new().match_parent(), move |c| {
        let (width, height) = (c.size().width, c.size().height);
        let x = c.start(width - size * 0.32);
        let center = Point::new(x, height - size * 0.28);
        c.transform(
            Affine::translate(center.x, center.y) * Affine::rotate(0.28),
        );
        let area = Rect::from_center_size(Point::ZERO, Size::square(size));
        c.within(area, |c| c.fill_shape(&shape, &color.into()));
    });
}

#[track_caller]
pub fn badge(
    ui: &mut Ui<'_>,
    icon: IconData,
    shape: MaterialShape,
    tone: Tone,
    size: f32,
) {
    ui.component(|ui| {
        let shape = shape.polygon().to_shape();
        let place =
            Modifier::new().square(size).background(tone.container, shape);
        ui.stack(place, |ui| {
            Icon::new(icon)
                .size(size * 0.48)
                .tint(tone.content)
                .modifier(Modifier::new().align(Align::CENTER))
                .show(ui);
        });
    });
}

#[track_caller]
pub fn title_bar(
    ui: &mut Ui<'_>,
    title: &'static str,
    actions: impl FnOnce(&mut Ui<'_>),
) {
    ui.component(|ui| {
        Row::new()
            .fill_width()
            .padding(Insets::new(EDGE + 4.0, 8.0, EDGE, 4.0))
            .spaced(8.0)
            .align(Cross::CENTER)
            .show(ui, |ui| {
                Text::new(title)
                    .style(TypeKey::DisplaySmall)
                    .max_lines(1)
                    .modifier(Modifier::new().weight(1.0))
                    .show(ui);
                actions(ui);
            });
    });
}

#[track_caller]
pub fn caption(ui: &mut Ui<'_>, text: &str) {
    let color = ui.colors().on_surface_variant;
    Text::new(text.to_uppercase())
        .style(TypeKey::LabelMediumEmphasized)
        .color(color)
        .modifier(Modifier::new().padding(Insets::new(6.0, 12.0, 6.0, 4.0)))
        .show(ui);
}

#[track_caller]
pub fn search_field(ui: &mut Ui<'_>, text: TextState, hint: &'static str) {
    ui.component(|ui| {
        let mut field = TextField::filled(text)
            .tonal()
            .placeholder(hint)
            .leading_icon(icons::SEARCH)
            .single_line()
            .shape(Shape::PILL)
            .modifier(Modifier::new().fill_width());
        if !text.with(str::is_empty) {
            field = field.trailing(move |ui| {
                IconButton::standard(icons::CLOSE, "Clear")
                    .on_click(move || text.set_text(""))
                    .show(ui);
            });
        }
        field.show(ui);
    });
}

#[must_use]
pub struct Entry {
    pub icon: IconData,
    pub shape: MaterialShape,
    pub tone: Tone,
    pub title: &'static str,
    pub summary: &'static str,
}

impl Entry {
    #[track_caller]
    pub fn show(
        self,
        ui: &mut Ui<'_>,
        corners: Corners,
        is_selected: bool,
        on_click: impl Fn() + 'static,
    ) {
        ui.component(|ui| {
            let style = Style::of(ui);
            let tone = if is_selected { style.stage } else { style.card() };
            let size = Modifier::new().fill_width();
            let tile = Tile::new(tone).corners(corners).modifier(size);
            tile.on_click(on_click).show(ui, |ui| {
                let row = Row::new().fill_width().align(Cross::CENTER);
                let row =
                    row.padding(Insets::symmetric(14.0, 12.0)).spaced(14.0);
                row.show(ui, |ui| {
                    badge(ui, self.icon, self.shape, self.tone, 46.0);
                    let text = Modifier::new().weight(1.0);
                    Column::new().modifier(text).show(ui, |ui| {
                        Text::new(self.title)
                            .style(TypeKey::TitleMediumEmphasized)
                            .show(ui);
                        Text::new(self.summary)
                            .style(TypeKey::BodyMedium)
                            .color(tone.content.fade(0.75))
                            .show(ui);
                    });
                    Icon::new(icons::CHEVRON_RIGHT)
                        .tint(tone.content.fade(0.6))
                        .show(ui);
                });
            });
        });
    }
}

#[track_caller]
pub fn appear(ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
    ui.component(|ui| {
        let motion = ui.theme().motion.default_spatial;
        let progress = ui.anim(0.0);
        ui.effect((), move || progress.animate_to(1.0, motion));
        let layer = Val::new(move || Layer {
            alpha: progress.get().clamp(0.0, 1.0),
            translation: Point::new(0.0, 24.0 * (1.0 - progress.get())),
            ..Layer::default()
        });
        ui.stack(Modifier::new().fill().layer(layer), content);
    });
}

#[track_caller]
pub fn page(ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
    ui.component(|ui| {
        let scroll = ui.scroll_state();
        let edges = ui.safe_area();
        let place = Modifier::new().fill().vertical_scroll(scroll);
        let place = place
            .padding(edges)
            .padding(Insets { bottom: EDGE, ..Insets::ZERO });
        Scrollbar::vertical(scroll).show(ui, |ui| {
            let page = Stack::new().modifier(place).align(Align::TOP_CENTER);
            page.show(ui, |ui| {
                let width = Modifier::new().width_in(0.0, 1080.0).fill_width();
                Column::new().modifier(width).show(ui, content);
            });
        });
    });
}
