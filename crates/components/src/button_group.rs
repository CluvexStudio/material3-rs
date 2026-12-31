use std::rc::Rc;

use material3_icons as icons;
use material3_locale::Label;
use material3_tokens::{connected_button_group_small, standard_button_group_small as standard};
use material3_ui::{
    Align, Anim, Arrange, Axis, Constraints, Interaction, Intrinsic, Measure, MeasureCx, Modifier,
    Motion, Role, Semantics, Size, State, Ui, Val,
};

use crate::button::{Button, ButtonShapes, ButtonStyle};
use crate::icon_button::{IconButton, IconButtonStyle};
use crate::menu::MenuItem;
use crate::overflow::overflow;
use crate::setters::setters;
use crate::theme::{Material, Theme};

/// A button in a [`ButtonGroup`].
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
pub enum GroupItem {
    /// A button with a label.
    Button(Button),
    /// A button with an icon.
    IconButton(IconButton),
}

impl From<Button> for GroupItem {
    fn from(button: Button) -> Self {
        Self::Button(button)
    }
}

impl From<IconButton> for GroupItem {
    fn from(button: IconButton) -> Self {
        Self::IconButton(button)
    }
}

impl GroupItem {
    fn interaction(&self) -> Option<Interaction> {
        match self {
            Self::Button(button) => button.interaction,
            Self::IconButton(button) => button.interaction,
        }
    }

    fn is_choice(&self) -> bool {
        match self {
            Self::Button(button) => button.selected.is_some(),
            Self::IconButton(button) => button.selected.is_some(),
        }
    }

    fn slack(&self, theme: &Theme) -> f32 {
        match self {
            Self::Button(button) => button.insets(theme).end,
            Self::IconButton(button) => button.padding(),
        }
    }

    fn more(&self, ui: &Ui<'_>) -> IconButton {
        let (style, size) = match self {
            Self::IconButton(button) => (button.style, button.size),
            Self::Button(button) => {
                let style = match button.style {
                    ButtonStyle::Filled => IconButtonStyle::Filled,
                    ButtonStyle::Tonal | ButtonStyle::Elevated => IconButtonStyle::Tonal,
                    ButtonStyle::Outlined => IconButtonStyle::Outlined,
                    ButtonStyle::Text => IconButtonStyle::Standard,
                };
                (style, button.size)
            }
        };
        let label = ui.label(Label::ButtonGroupMoreOptions);
        IconButton::new(style, icons::MORE_VERT, label).size(size)
    }

    fn has_state(&self) -> bool {
        match self {
            Self::Button(button) => button.is_on().is_some(),
            Self::IconButton(button) => button.is_on().is_some(),
        }
    }

    fn menu_item(&self) -> MenuItem<'static> {
        let (item, icon) = match self {
            Self::Button(button) => (MenuItem::from(button), button.icon.clone()),
            Self::IconButton(button) => (MenuItem::from(button), button.icon.clone()),
        };
        item.icon(icon)
    }

    fn show(
        self,
        ui: &mut Ui<'_>,
        place: Modifier,
        interaction: Interaction,
        shapes: Option<ButtonShapes>,
    ) {
        macro_rules! show {
            ($button:ident) => {{
                $button.modifier = place.then($button.modifier);
                $button.interaction = Some(interaction);
                if $button.shape.is_none() {
                    $button.shapes = $button.shapes.or(shapes);
                }
                $button.show(ui);
            }};
        }
        match self {
            Self::Button(mut button) => {
                button.one_line = true;
                show!(button);
            }
            Self::IconButton(mut button) => show!(button),
        }
    }
}

/// A row of buttons that belong together.
///
/// Buttons that do not fit into the row move to a menu at its end. A [`Modifier::weight`] on the
/// buttons distributes the free space between them.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let period = ui.remember(|| 0);
/// let names = ["Day", "Week", "Month"].into_iter().enumerate();
/// ButtonGroup::connected()
///     .items(names.map(|(i, name)| {
///         Button::tonal(name).selected(period.get() == i).on_click(move || period.set(i))
///     }))
///     .label("Period")
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the group"]
pub struct ButtonGroup {
    items: Vec<GroupItem>,
    is_connected: bool,
    modifier: Modifier,
    label: Option<Rc<str>>,
    arrange: Arrange,
    align: Align,
    growth: f32,
    more: Option<IconButton>,
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroup {
    /// Creates a group in which a pressed button grows and its neighbors make room.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            is_connected: false,
            modifier: Modifier::new(),
            label: None,
            arrange: Arrange::spaced(standard::BETWEEN_SPACE),
            align: Align::TOP_START,
            growth: standard::PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT / 100.0,
            more: None,
        }
    }

    /// Creates a group of buttons close to each other, of which only the outer corners are round.
    ///
    /// It suits choices, with [`Button::selected`] or [`Button::toggle`].
    pub fn connected() -> Self {
        Self {
            is_connected: true,
            arrange: Arrange::spaced(connected_button_group_small::BETWEEN_SPACE),
            growth: 0.0,
            ..Self::new()
        }
    }

    /// Adds a button.
    pub fn item(mut self, button: impl Into<GroupItem>) -> Self {
        self.items.push(button.into());
        self
    }

    /// Adds several buttons.
    pub fn items(mut self, buttons: impl IntoIterator<Item = impl Into<GroupItem>>) -> Self {
        self.items.extend(buttons.into_iter().map(Into::into));
        self
    }

    setters!(modifier label);

    /// Sets how the buttons are distributed over the width.
    pub fn arrange(mut self, arrange: Arrange) -> Self {
        self.arrange = arrange;
        self
    }

    /// Sets the space between the buttons in dp. The default is 12, and 2 in connected groups.
    pub fn spaced(self, gap: f32) -> Self {
        self.arrange(Arrange::spaced(gap))
    }

    /// Sets the vertical alignment of buttons with different heights. The default is the top.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets how much a pressed button grows, as a part of its width.
    ///
    /// The default is 0.15, and 0.0 in connected groups. The neighbors shrink at most by their
    /// padding.
    #[doc(alias = "expandedRatio")]
    pub fn growth(mut self, growth: f32) -> Self {
        self.growth = growth;
        self
    }

    /// Sets the button that opens the menu with the buttons that do not fit.
    ///
    /// By default it has three dots and the style and size of the first button.
    #[doc(alias = "overflowIndicator")]
    pub fn more_button(mut self, button: IconButton) -> Self {
        self.more = Some(button);
        self
    }

    /// Adds the group to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let count = self.items.len();
        let shown = ui.remember(|| count);
        let mut interactions = Vec::with_capacity(count);
        let mut parts = Vec::with_capacity(count);
        for item in &self.items {
            let interaction = item.interaction().unwrap_or_else(|| ui.interaction());
            let motion = theme.motion.fast_spatial;
            let grown = (self.growth > 0.0).then(|| grow_on_press(ui, interaction, motion));
            interactions.push(interaction);
            parts.push(Part { grown, slack: item.slack(&theme) });
        }
        let mut semantics = Semantics::default();
        if self.items.iter().any(GroupItem::is_choice) {
            semantics = Semantics::role(Role::RadioGroup);
        }
        semantics.label = self.label;

        let Self { arrange, align, growth, .. } = self;
        let row = GroupLayout { parts, arrange, align, growth, shown };
        ui.layout(self.modifier.semantics(semantics), row, |ui| {
            let shapes =
                |i, count| self.is_connected.then(|| ButtonShapes::connected(&theme, i, count));
            for (i, (item, interaction)) in self.items.iter().zip(interactions).enumerate() {
                let fits = Val::new(move || i < shown.get());
                let place = Modifier::new().visible(fits);
                item.clone().show(ui, place, interaction, shapes(i, count));
            }
            let Some(first) = self.items.first() else { return };
            let mut button = self.more.unwrap_or_else(|| first.more(ui));
            if button.shape.is_none() {
                button.shapes = button.shapes.or(shapes(1, 2));
            }
            let has_state = self.items.iter().any(GroupItem::has_state);
            overflow(
                ui,
                button,
                move || shown.get() < count,
                has_state,
                |ui| {
                    let hidden = self.items.iter().skip(shown.get());
                    hidden.for_each(|item| item.menu_item().show(ui));
                },
            );
        });
    }
}

fn grow_on_press(ui: &mut Ui<'_>, interaction: Interaction, motion: Motion) -> Anim<f32> {
    const VISIBLE: f32 = 0.75;
    let grown = ui.anim(0.0);
    ui.watch(move || {
        if interaction.is_pressed() {
            grown.animate_to(1.0, motion);
        } else if grown.target() > 0.0 && grown.get() > VISIBLE {
            grown.animate_to(0.0, motion);
        }
    });
    grown
}

struct Part {
    grown: Option<Anim<f32>>,
    slack: f32,
}

struct GroupLayout {
    parts: Vec<Part>,
    arrange: Arrange,
    align: Align,
    growth: f32,
    shown: State<usize>,
}

impl Measure for GroupLayout {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let count = self.parts.len();
        let gap = cx.round(self.arrange.gap());
        let total = |widths: &[f32]| {
            widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32
        };
        let mut widths = self.widths(cx, c, gap);
        let mut shown = count;
        let mut sizes = Vec::with_capacity(count + 1);
        let mut more = None;
        if total(&widths) > c.max_width + 0.01 {
            let size = cx.measure(count, c.loose());
            let mut left = c.max_width - size.width;
            let fits = |width: &&f32| {
                left -= **width + gap;
                left >= 0.0
            };
            shown = widths.iter().take_while(fits).count();
            more = Some(size);
        }
        if !cx.is_intrinsic() {
            self.shown.set(shown);
        }
        widths.truncate(shown);
        self.squeeze(cx, &mut widths);
        for (i, &width) in widths.iter().enumerate() {
            sizes.push((i, cx.measure(i, Constraints::new(width, width, 0.0, c.max_height))));
        }
        sizes.extend(more.map(|size| (count, size)));

        let height = sizes.iter().fold(c.min_height, |height, (_, size)| height.max(size.height));
        let used = sizes.iter().map(|(_, size)| size.width + gap).sum::<f32>() - gap;
        let width = c.constrain_width(used.max(0.0));
        let (mut x, between) = self.arrange.distribute(width - used, sizes.len().max(1));
        for (child, size) in sizes {
            let align = cx.align(child).unwrap_or(self.align);
            cx.place_start(child, x, (height - size.height) * (align.y + 1.0) / 2.0, width);
            x += size.width + gap + between;
        }
        Size::new(width, height)
    }
}

impl GroupLayout {
    fn widths(&self, cx: &mut MeasureCx<'_>, c: Constraints, gap: f32) -> Vec<f32> {
        let count = self.parts.len();
        let mut widths = Vec::with_capacity(count);
        for i in 0..count {
            widths.push(cx.intrinsic(i, Axis::Horizontal, Intrinsic::Max, c.max_height));
        }
        let mut open: Vec<usize> = (0..count).filter(|&i| cx.weight(i) > 0.0).collect();
        let mut left = if c.max_width.is_finite() { c.max_width } else { c.min_width };
        left -= gap * count.saturating_sub(1) as f32;
        left -= (0..count).filter(|i| !open.contains(i)).map(|i| widths[i]).sum::<f32>();
        let weight = |open: &[usize]| open.iter().map(|&i| cx.weight(i)).sum::<f32>();
        loop {
            let unit = left / weight(&open);
            let Some(at) = open.iter().position(|&i| widths[i] > unit * cx.weight(i)) else {
                break;
            };
            left -= widths[open.remove(at)];
        }
        let mut total = weight(&open);
        for i in open {
            widths[i] = cx.round(left * cx.weight(i) / total);
            left -= widths[i];
            total -= cx.weight(i);
        }
        widths
    }

    fn squeeze(&self, cx: &MeasureCx<'_>, widths: &mut [f32]) {
        for i in 0..widths.len() {
            let Some(grown) = self.parts[i].grown else { continue };
            let grown = grown.get();
            let beside = [i.checked_sub(1), Some(i + 1).filter(|&next| next < widths.len())];
            let beside = || beside.into_iter().flatten();
            let most = self.growth * widths[i] / beside().count().max(1) as f32;
            let most = beside().fold(most, |most, next| most.min(self.parts[next].slack));
            for next in beside() {
                let taken = cx.round(grown * most).min(widths[next]);
                widths[next] -= taken;
                widths[i] += taken;
            }
        }
    }
}
