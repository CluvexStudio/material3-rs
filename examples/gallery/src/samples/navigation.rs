use std::rc::Rc;

use material3::prelude::*;

use crate::art::{NAMES, picture};

const PLACES: [(IconData, IconData, &str); 3] = [
    (icons::HOME, icons::HOME.filled(), "Home"),
    (icons::SEARCH, icons::SEARCH.filled(), "Search"),
    (icons::PERSON, icons::PERSON.filled(), "Profile"),
];

fn lakes(ui: &mut Ui<'_>) {
    let edges = ui.safe_area();
    let fill = Modifier::new().fill();
    LazyList::column(30).padding(edges).modifier(fill).show(ui, |ui, i| {
        ListItem::new(format!("Lake {}", i + 1))
            .leading_icon(icons::WATER)
            .show(ui);
    });
}

fn tools(ui: &mut Ui<'_>) {
    IconButton::standard(icons::UNDO, "Undo").show(ui);
    IconButton::standard(icons::REDO, "Redo").show(ui);
    IconButton::standard(icons::FORMAT_BOLD, "Bold").show(ui);
}

fn places(ui: &mut Ui<'_>, chosen: State<usize>) {
    for (i, (icon, filled, name)) in PLACES.into_iter().enumerate() {
        ui.key(name, |ui| {
            NavigationItem::new(icon, name)
                .selected_icon(filled)
                .selected(chosen.get() == i)
                .on_click(move || chosen.set(i))
                .show(ui);
        });
    }
}

pub fn app_bar_large(ui: &mut Ui<'_>) {
    let scroll = BarScroll::exit_until_collapsed(ui);
    let bar = |ui: &mut Ui<'_>| {
        TopAppBar::large_flexible("Lakes")
            .subtitle("Scroll, and the bar makes room")
            .navigation_icon(|ui| {
                IconButton::standard(icons::ARROW_BACK, "Back").show(ui);
            })
            .scroll(scroll)
            .show(ui);
    };
    Scaffold::new().top_bar(bar).show(ui, lakes);
}

pub fn app_bar_small(ui: &mut Ui<'_>) {
    let scroll = BarScroll::enter_always(ui);
    let bar = |ui: &mut Ui<'_>| {
        TopAppBar::small("Lakes")
            .centered()
            .actions(|ui| {
                IconButton::standard(icons::SEARCH, "Search").show(ui);
            })
            .scroll(scroll)
            .show(ui);
    };
    Scaffold::new().top_bar(bar).show(ui, lakes);
}

pub fn app_bar_bottom(ui: &mut Ui<'_>) {
    let scroll = BarScroll::exit_always(ui);
    let bar = |ui: &mut Ui<'_>| {
        BottomAppBar::flexible().scroll(scroll).show(ui, tools);
    };
    Scaffold::new().bottom_bar(bar).show(ui, lakes);
}

pub fn toolbar_floating(ui: &mut Ui<'_>) {
    let is_expanded = ui.remember(|| true);
    let collapse = CollapseOnScroll::new(ui, is_expanded);
    let fill = Modifier::new().fill().nested_scroll(Rc::new(collapse));
    let bottom = Modifier::new().align(Align::BOTTOM_CENTER).padding_all(16.0);
    Stack::new().modifier(fill).show(ui, |ui| {
        lakes(ui);
        FloatingToolbar::horizontal()
            .vibrant()
            .expanded(is_expanded.get())
            .fab(Fab::new(icons::ADD, "Add"))
            .modifier(bottom)
            .show(ui, tools);
    });
}

pub fn tabs_primary(ui: &mut Ui<'_>) {
    let pages = ui.lazy_state();
    Tabs::primary(pages.page()).pager(pages).show(ui, |ui| {
        for (icon, _, name) in PLACES {
            ui.key(name, |ui| Tab::new(name).icon(icon).show(ui));
        }
    });
    let size = Modifier::new().fill_width().height(120.0);
    LazyList::row(PLACES.len())
        .state(pages)
        .paged()
        .modifier(size)
        .show(ui, |ui, i| picture(ui, i, Modifier::new().fill()));
}

pub fn tabs_secondary(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| 0);
    Tabs::secondary(chosen.get()).on_change(move |i| chosen.set(i)).show(
        ui,
        |ui| {
            for name in ["Overview", "Details", "Reviews"] {
                ui.key(name, |ui| Tab::new(name).show(ui));
            }
        },
    );
}

pub fn navigation_bar(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| 0);
    NavigationBar::new().show(ui, |ui| places(ui, chosen));
}

pub fn navigation_bar_floating(ui: &mut Ui<'_>) {
    let chosen = ui.remember(|| 0);
    FloatingNavigationBar::new()
        .icon_position(IconPosition::Start)
        .labels(NavigationLabels::Selected)
        .show(ui, |ui| places(ui, chosen));
}

pub fn navigation_rail(ui: &mut Ui<'_>) {
    let (chosen, is_wide) = (ui.remember(|| 0), ui.remember(|| false));
    NavigationRail::new()
        .expanded(is_wide.get())
        .header(move |ui| {
            IconButton::standard(icons::MENU, "Expand")
                .modifier(Modifier::new().padding_xy(20.0, 0.0))
                .on_click(move || is_wide.toggle())
                .show(ui);
        })
        .show(ui, |ui| places(ui, chosen));
}

pub fn navigation_drawer(ui: &mut Ui<'_>) {
    let (chosen, is_open) = (ui.remember(|| 0), ui.remember(|| false));
    NavigationDrawer::modal(is_open.get())
        .on_change(move |open| is_open.set(open))
        .sheet(|ui| places(ui, chosen))
        .show(ui, |ui| {
            Stack::new().fill().align(Align::CENTER).show(ui, |ui| {
                Button::filled("Open")
                    .on_click(move || is_open.set(true))
                    .show(ui);
            });
        });
}

pub fn panes(ui: &mut Ui<'_>) {
    let panes = Panes::list_detail().navigator(ui);
    PaneScaffold::new(panes)
        .list(|ui| {
            Column::new().show(ui, |ui| {
                for (i, name) in NAMES.into_iter().take(5).enumerate() {
                    ui.key(name, |ui| {
                        ListItem::new(name)
                            .leading_icon(icons::LANDSCAPE)
                            .on_click(move || panes.go_to(Pane::DETAIL, i))
                            .show(ui);
                    });
                }
            });
        })
        .detail(|ui| {
            let i = panes.content(Pane::DETAIL).unwrap_or(0);
            picture(ui, i, Modifier::new().fill());
        })
        .show(ui);
}
