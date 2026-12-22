use material3_icons as icons;
use material3_ui::{Modifier, Ui, Val};

use crate::button::Button;
use crate::icon_button::IconButton;
use crate::menu::{Menu, MenuGroup, MenuItem};

macro_rules! from_button {
    ($($button:ident)*) => {$(
        impl From<&$button> for MenuItem<'static> {
            fn from(button: &$button) -> Self {
                let mut item = Self::new(button.label.clone()).enabled(button.enabled).closes(true);
                if button.is_on() == Some(true) {
                    item = item.trailing_icon(icons::CHECK);
                }
                if let Some((checked, on_change)) = button.toggle.clone() {
                    item = item.toggle(checked, move |checked| on_change(checked));
                }
                if let Some(selected) = button.selected {
                    item = item.selected(selected);
                }
                if let Some(on_click) = button.on_click.clone() {
                    item = item.on_click(move || on_click());
                }
                item
            }
        }
    )*};
}

from_button!(Button IconButton);

pub(crate) fn overflow(
    ui: &mut Ui<'_>,
    button: IconButton,
    is_needed: impl Fn() -> bool + Copy + 'static,
    has_state: bool,
    items: impl FnOnce(&mut Ui<'_>),
) {
    ui.stack(Modifier::new().visible(Val::new(is_needed)), |ui| {
        let open = ui.remember(|| false);
        ui.watch(move || {
            if !is_needed() {
                open.set(false);
            }
        });
        button.tooltip().on_click(move || open.toggle()).show(ui);
        let new = if has_state { Menu::grouped } else { Menu::new };
        new(open.get())
            .on_dismiss(move || open.set(false))
            .show(ui, |ui| if has_state { MenuGroup::new().show(ui, items) } else { items(ui) });
    });
}
