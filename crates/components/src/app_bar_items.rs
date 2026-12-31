use material3_icons as icons;
use material3_locale::Label;
use material3_ui::{Axis, Constraints, Measure, MeasureCx, Modifier, Size, State, Ui, Val};

use crate::icon_button::IconButton;
use crate::menu::MenuItem;
use crate::overflow::overflow;
use crate::setters::{Slot, setters};
use crate::theme::Material;

/// An action of [`AppBarItems`], which appears in the bar or in its menu.
///
/// An [`IconButton`] converts into an item whose menu entry has the same icon, label and function.
#[must_use = "add it to `AppBarItems`"]
pub struct AppBarItem<'a> {
    bar: Slot<'a>,
    menu: Slot<'a>,
    has_state: bool,
}

impl<'a> AppBarItem<'a> {
    /// Creates an item from its content in the bar and its content in the menu.
    #[doc(alias = "customItem")]
    pub fn new(bar: impl FnOnce(&mut Ui<'_>) + 'a, menu: impl FnOnce(&mut Ui<'_>) + 'a) -> Self {
        Self { bar: Box::new(bar), menu: Box::new(menu), has_state: false }
    }
}

impl From<IconButton> for AppBarItem<'_> {
    fn from(button: IconButton) -> Self {
        let (item, has_state) = (MenuItem::from(&button), button.is_on().is_some());
        Self { has_state, ..Self::new(|ui| button.tooltip().show(ui), |ui| item.show(ui)) }
    }
}

/// A row or column of actions, of which those without space move into a menu.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// TopAppBar::small("Photo")
///     .actions(|ui| {
///         AppBarItems::row()
///             .item(IconButton::standard(icons::SHARE, "Share"))
///             .item(IconButton::standard(icons::EDIT, "Edit"))
///             .item(IconButton::standard(icons::DELETE, "Delete"))
///             .max_items(2)
///             .show(ui);
///     })
///     .show(ui);
/// # }
/// ```
#[doc(alias = "AppBarScope")]
#[must_use = "call `show` to add the items"]
pub struct AppBarItems<'a> {
    axis: Axis,
    items: Vec<AppBarItem<'a>>,
    max: usize,
    more: Option<IconButton>,
    modifier: Modifier,
}

impl<'a> AppBarItems<'a> {
    /// Creates items beside each other.
    #[doc(alias = "AppBarRow")]
    pub fn row() -> Self {
        Self::along(Axis::Horizontal)
    }

    /// Creates items below each other.
    #[doc(alias = "AppBarColumn")]
    pub fn column() -> Self {
        Self::along(Axis::Vertical)
    }

    fn along(axis: Axis) -> Self {
        Self { axis, items: Vec::new(), max: usize::MAX, more: None, modifier: Modifier::new() }
    }

    setters!(modifier);

    /// Adds an item at the end.
    pub fn item(mut self, item: impl Into<AppBarItem<'a>>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds several items at the end.
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<AppBarItem<'a>>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    /// Sets how many items are visible at most, including the button for the menu. By default the
    /// space decides.
    #[doc(alias = "maxItemCount")]
    pub fn max_items(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// Sets the button that opens the menu. By default it has an icon with three dots.
    #[doc(alias = "overflowIndicator")]
    #[doc(alias = "AppBarOverflowIndicator")]
    pub fn more_button(mut self, button: IconButton) -> Self {
        self.more = Some(button);
        self
    }

    /// Adds the items to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let count = self.items.len();
        let has_state = self.items.iter().any(|item| item.has_state);
        let shown = ui.remember(|| count);
        let layout = Fitting { axis: self.axis, count, max: self.max, shown };
        ui.layout(self.modifier, layout, |ui| {
            let mut in_menu = Vec::with_capacity(count);
            for (i, item) in self.items.into_iter().enumerate() {
                let fits = Modifier::new().visible(Val::new(move || i < shown.get()));
                ui.key(i, |ui| ui.stack(fits, item.bar));
                in_menu.push(item.menu);
            }
            let button = self.more.unwrap_or_else(|| {
                let label = ui.label(Label::FloatingToolbarMoreOptions);
                IconButton::standard(icons::MORE_VERT, label)
            });
            overflow(
                ui,
                button,
                move || shown.get() < count,
                has_state,
                |ui| {
                    for (i, item) in in_menu.into_iter().enumerate().skip(shown.get()) {
                        ui.key(i, item);
                    }
                },
            );
        });
    }
}

struct Fitting {
    axis: Axis,
    count: usize,
    max: usize,
    shown: State<usize>,
}

impl Measure for Fitting {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (axis, count) = (self.axis, self.count);
        let space = c.along(axis).1 + 0.01;
        let mut sizes: Vec<_> = (0..count).map(|i| (i, cx.measure(i, c.loose()))).collect();
        let total: f32 = sizes.iter().map(|(_, size)| axis.main(*size)).sum();
        if count > self.max || total > space {
            let more = cx.measure(count, c.loose());
            let mut left = space - axis.main(more);
            sizes.truncate(self.max.saturating_sub(1));
            let fits = |(_, size): &&(usize, Size)| {
                left -= axis.main(*size);
                left >= 0.0
            };
            sizes.truncate(sizes.iter().take_while(fits).count());
            sizes.push((count, more));
        }
        if !cx.is_intrinsic() {
            self.shown.set(sizes.iter().filter(|(child, _)| *child < count).count());
        }

        let (length, thickness) = sizes.iter().fold((0.0, 0.0_f32), |(main, cross), (_, size)| {
            (main + axis.main(*size), cross.max(axis.cross(*size)))
        });
        let own = c.constrain(axis.size(length, thickness));
        let mut at = 0.0;
        for (child, size) in sizes {
            let place = axis.point(at, (axis.cross(own) - axis.cross(size)) / 2.0);
            cx.place_start(child, place.x, place.y, own.width);
            at += axis.main(size);
        }
        own
    }
}
