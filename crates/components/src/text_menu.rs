use material3_locale::Label;
use material3_tokens::{TypeKey, menu};
use material3_ui::{
    Align, Color, Column, Insets, Modifier, Placement, Point, Popup, Rect, Role, Row, Semantics,
    Shape, Stack, TextActions, Ui, Val,
};

use crate::menu::{MenuItem, MenuPosition};
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;

const GAP: f32 = 8.0;
const MARGIN: f32 = 16.0;
const HEIGHT: f32 = 48.0;

pub(crate) fn text_menu(ui: &mut Ui<'_>, actions: &TextActions) {
    type Action = (Label, char, bool, fn(&TextActions));
    let all: [Action; 4] = [
        (Label::Cut, 'X', actions.can_cut(), TextActions::cut),
        (Label::Copy, 'C', actions.can_copy(), TextActions::copy),
        (Label::Paste, 'V', actions.can_paste(), TextActions::paste),
        (Label::SelectAll, 'A', actions.can_select_all(), TextActions::select_all),
    ];
    let possible = || all.into_iter().filter(|(_, _, possible, _)| *possible);
    if possible().next().is_none() {
        return;
    }

    let theme = ui.theme();
    let (opacity, motion) = (ui.anim(0.0), theme.motion.fast_effects);
    ui.effect((), move || opacity.animate_to(1.0, motion));
    let surface = Surface::new()
        .modifier(Modifier::new().alpha(Val::new(move || opacity.get())))
        .color(ui.colors().surface_container)
        .elevation(menu::CONTAINER_ELEVATION);

    if !actions.is_for_mouse() {
        let surface = surface.shape(Shape::PILL).semantics(Semantics::role(Role::Toolbar));
        let (modifier, color) = surface.decorate(ui);
        let scroll = ui.scroll_state();
        let edges = Insets::horizontal(MARGIN);
        Popup::new(toolbar_place(actions)).show(ui, Modifier::new().padding(edges), |ui| {
            let row = Row::new().modifier(modifier.horizontal_scroll(scroll));
            row.show(ui, |ui| {
                for (label, _, _, run) in possible() {
                    let actions = actions.clone();
                    let label = ui.label(label);
                    ui.key(label, |ui| {
                        let item = Surface::new()
                            .color(Color::TRANSPARENT)
                            .content_color(color.clone())
                            .semantics(Semantics::role(Role::Button))
                            .on_click(move || run(&actions));
                        let (modifier, color) = item.decorate(ui);
                        let modifier = modifier.min_size(HEIGHT, HEIGHT).padding_xy(MARGIN, 0.0);
                        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
                            Text::new(label).style(TypeKey::LabelLarge).color(color).show(ui);
                        });
                    });
                }
            });
        });
        return;
    }

    let shape = theme.corners(menu::CONTAINER_SHAPE);
    let surface = surface.shape(shape).semantics(Semantics::role(Role::Menu));
    let (modifier, color) = surface.decorate(ui);
    let (target, closing) = (actions.clone(), actions.clone());
    let place = move |p: &Placement| match target.target(p) {
        Some(anchor) => {
            let p = Placement { anchor, ..*p };
            MenuPosition::Below.place(&p, Point::ZERO, Point::new(GAP, GAP))
        }
        None => out_of_sight(),
    };
    Popup::new(place).on_dismiss(move || closing.close()).show(ui, modifier, |ui| {
        let column = Column::new().modifier(Modifier::new().padding_xy(0.0, GAP).intrinsic_width());
        ui.with_color(color, |ui| {
            column.show(ui, |ui| {
                for (label, key, _, run) in possible() {
                    let actions = actions.clone();
                    let label = ui.label(label);
                    ui.key(label, |ui| {
                        MenuItem::new(label)
                            .shortcut(shortcut(key))
                            .on_click(move || run(&actions))
                            .show(ui);
                    });
                }
            });
        });
    });
}

fn shortcut(key: char) -> String {
    if cfg!(target_vendor = "apple") { format!("⌘{key}") } else { format!("Ctrl+{key}") }
}

fn out_of_sight() -> Point {
    Point::new(-10_000.0, -10_000.0)
}

fn toolbar_place(actions: &TextActions) -> impl Fn(&Placement) -> Point + 'static {
    let actions = actions.clone();
    move |p| actions.target(p).map_or_else(out_of_sight, |text| toolbar_at(p, text))
}

fn toolbar_at(p: &Placement, text: Rect) -> Point {
    let (area, size) = (p.area, p.size);
    let x = (text.center().x - size.width / 2.0).min(area.x1 - size.width).max(area.x0);
    let (above, below) = (text.y0 - GAP - size.height, text.y1 + GAP);
    let y = if above >= area.y0 {
        above
    } else if below + size.height <= area.y1 {
        below
    } else {
        area.y0 + GAP
    };
    Point::new(x, y)
}
