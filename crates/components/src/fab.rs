use std::rc::Rc;

use material3_tokens::{
    ShapeKey, TypeKey, extended_fab_large, extended_fab_medium, extended_fab_small, fab_baseline,
    fab_large, fab_medium, fab_primary_container, fab_small,
};
use material3_ui::{
    Align, Color, Constraints, Interaction, Layer, MeasureCx, Modifier, Point, Role, Semantics,
    Shape, Size, Stack, Ui, Val,
};

use crate::icon::{IconSource, ToIcon};
use crate::surface::{Elevation, Surface};
use crate::text::Text;
use crate::theme::{Content, Material};

/// The size of a [`Fab`] or an [`ExtendedFab`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "SmallFloatingActionButton")]
#[doc(alias = "MediumFloatingActionButton")]
#[doc(alias = "LargeFloatingActionButton")]
#[doc(alias = "SmallExtendedFloatingActionButton")]
#[doc(alias = "MediumExtendedFloatingActionButton")]
#[doc(alias = "LargeExtendedFloatingActionButton")]
pub enum FabSize {
    /// 40 dp high. An extended button is 56 dp high.
    Small,
    /// 56 dp high.
    #[default]
    Regular,
    /// 80 dp high.
    Medium,
    /// 96 dp high.
    Large,
}

pub(crate) struct Metrics {
    pub(crate) size: f32,
    pub(crate) icon_size: f32,
    pub(crate) shape: ShapeKey,
    label: TypeKey,
}

impl FabSize {
    pub(crate) fn metrics(self) -> Metrics {
        macro_rules! metrics {
            ($t:ident) => {
                Metrics {
                    size: $t::CONTAINER_HEIGHT,
                    icon_size: $t::ICON_SIZE,
                    shape: $t::CONTAINER_SHAPE,
                    label: extended_fab_small::LABEL_TEXT,
                }
            };
        }
        match self {
            Self::Small => metrics!(fab_small),
            Self::Regular => metrics!(fab_baseline),
            Self::Medium => metrics!(fab_medium),
            Self::Large => metrics!(fab_large),
        }
    }

    fn extended(self) -> Extended {
        macro_rules! extended {
            ($t:ident, $label:expr) => {
                Extended {
                    metrics: Metrics {
                        size: $t::CONTAINER_HEIGHT,
                        icon_size: $t::ICON_SIZE,
                        shape: $t::CONTAINER_SHAPE,
                        label: $label,
                    },
                    leading: $t::LEADING_SPACE,
                    space: $t::ICON_LABEL_SPACE,
                    trailing: $t::TRAILING_SPACE,
                }
            };
        }
        match self {
            Self::Small | Self::Regular => extended!(extended_fab_small, TypeKey::TitleMedium),
            Self::Medium => extended!(extended_fab_medium, extended_fab_medium::LABEL_TEXT),
            Self::Large => extended!(extended_fab_large, extended_fab_large::LABEL_TEXT),
        }
    }
}

#[derive(Clone)]
struct Base {
    label: Rc<str>,
    size: FabSize,
    visible: bool,
    origin: Align,
    modifier: Modifier,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    shape: Option<Val<Shape>>,
    elevation: Elevation,
    on_click: Option<Rc<dyn Fn()>>,
    interaction: Option<Interaction>,
}

impl Base {
    fn new(label: Rc<str>) -> Self {
        Self {
            label,
            size: FabSize::default(),
            visible: true,
            origin: Align::BOTTOM_END,
            modifier: Modifier::new(),
            color: None,
            content_color: None,
            shape: None,
            elevation: ELEVATION,
            on_click: None,
            interaction: None,
        }
    }

    fn show(self, ui: &mut Ui<'_>, m: Metrics, content: impl FnOnce(&mut Ui<'_>, Modifier)) {
        pop(ui, self.visible, self.origin, |ui, layer| {
            let theme = ui.theme();
            let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
            let color = self
                .color
                .unwrap_or_else(|| theme.color(fab_primary_container::CONTAINER_COLOR).into());
            let mut surface = Surface::new()
                .modifier(self.modifier.then(layer))
                .color(color)
                .shape(self.shape.unwrap_or_else(|| theme.corners(m.shape).into()))
                .tonal_elevation(self.elevation.rest)
                .elevation(self.elevation.animate(ui, true, interaction))
                .interaction(interaction)
                .semantics(Semantics::role(Role::Button).label(self.label))
                .click(self.on_click);
            if let Some(color) = self.content_color {
                surface = surface.content_color(color);
            }
            let (modifier, color) = surface.decorate(ui);
            let ambient = Content { color, style: theme.style(m.label), icon_size: m.icon_size };
            ui.provide(ambient, |ui| content(ui, modifier));
        });
    }
}

const ELEVATION: Elevation = Elevation {
    rest: fab_primary_container::CONTAINER_ELEVATION,
    pressed: fab_primary_container::PRESSED_CONTAINER_ELEVATION,
    focused: fab_primary_container::FOCUSED_CONTAINER_ELEVATION,
    hovered: fab_primary_container::HOVERED_CONTAINER_ELEVATION,
    dragged: fab_primary_container::CONTAINER_ELEVATION,
    disabled: fab_primary_container::CONTAINER_ELEVATION,
};

const HIDDEN_SCALE: f32 = 0.2;

pub(crate) fn pop(
    ui: &mut Ui<'_>,
    visible: bool,
    origin: Align,
    content: impl FnOnce(&mut Ui<'_>, Modifier),
) {
    let motion = ui.theme().motion;
    let size = ui.animate(visible as u8 as f32, motion.fast_spatial);
    let x = if ui.is_rtl() { -origin.x } else { origin.x };
    let origin = Point::new((1.0 + x) / 2.0, (1.0 + origin.y) / 2.0);
    ui.presence(visible, motion.fast_effects, motion.fast_effects, |ui, alpha| {
        let layer = Val::new(move || Layer {
            alpha: alpha.get(),
            origin,
            ..Layer::scale(HIDDEN_SCALE + (1.0 - HIDDEN_SCALE) * size.get())
        });
        content(ui, Modifier::new().layer(layer));
    });
}

macro_rules! base_setters {
    () => {
        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.base.modifier = self.base.modifier.then(modifier);
            self
        }

        /// Sets the size. The default is [`FabSize::Regular`].
        pub fn size(mut self, size: FabSize) -> Self {
            self.base.size = size;
            self
        }

        /// Calls `f` when the component is clicked, also with the keyboard or by a screen reader.
        pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
            self.base.on_click = Some(Rc::new(f));
            self
        }

        /// Shows or hides the button with an animation. The default is `true`.
        pub fn visible(mut self, visible: bool) -> Self {
            self.base.visible = visible;
            self
        }

        /// Sets the point from which the button grows when it appears. The default is
        /// [`Align::BOTTOM_END`].
        pub fn origin(mut self, origin: Align) -> Self {
            self.base.origin = origin;
            self
        }

        /// Sets the color of the container. The default is
        /// [`ColorScheme::primary_container`](crate::ColorScheme::primary_container).
        pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
            self.base.color = Some(color.into());
            self
        }

        /// Sets the color of texts and icons inside. By default it matches the color of the
        /// container.
        pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
            self.base.content_color = Some(color.into());
            self
        }

        /// Sets the shape. By default it follows from the theme and the size.
        pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
            self.base.shape = Some(shape.into());
            self
        }

        /// Sets the height of the shadow in dp, or an [`Elevation`] with a height for every state.
        ///
        /// The default is 6 dp, and 8 dp while the mouse is over the button.
        pub fn elevation(mut self, elevation: impl Into<Elevation>) -> Self {
            self.base.elevation = elevation.into();
            self
        }

        /// Reports presses, hovering, dragging and focus to `interaction`, so that others can
        /// follow them.
        pub fn interaction(mut self, interaction: Interaction) -> Self {
            self.base.interaction = Some(interaction);
            self
        }
    };
}

/// A floating action button, for the most important action of a screen.
///
/// [`Scaffold::fab`](crate::Scaffold::fab) places it above the content.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Fab::new(icons::EDIT, "Write a message").on_click(|| println!("write")).show(ui);
/// # }
/// ```
#[doc(alias = "FloatingActionButton")]
#[derive(Clone)]
#[must_use = "call `show` to add the button"]
pub struct Fab {
    base: Base,
    icon: Option<IconSource>,
}

impl Fab {
    /// Creates a button with an icon. Screen readers announce `label`.
    pub fn new(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self { base: Base::new(label.into()), icon: icon.to_icon() }
    }

    base_setters!();

    /// Adds the button to the interface.
    #[track_caller]
    pub fn show(mut self, ui: &mut Ui<'_>) {
        let icon = self.icon.take();
        ui.component(|ui| self.build(ui, |ui| ui.icon(icon)));
    }

    /// Adds the button with your own content instead of the icon.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let m = self.base.size.metrics();
        let side = m.size;
        self.base.show(ui, m, |ui, modifier| {
            let modifier = modifier.default_min_size(side, side);
            Stack::new().modifier(modifier).align(Align::CENTER).show(ui, content);
        });
    }
}

struct Extended {
    metrics: Metrics,
    leading: f32,
    space: f32,
    trailing: f32,
}

/// A floating action button with a label, which can collapse to its icon.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_at_top = ui.remember(|| true);
/// ExtendedFab::new("Compose")
///     .icon(icons::EDIT)
///     .expanded(is_at_top.get())
///     .on_click(|| println!("compose"))
///     .show(ui);
/// # }
/// ```
#[doc(alias = "ExtendedFloatingActionButton")]
#[derive(Clone)]
#[must_use = "call `show` to add the button"]
pub struct ExtendedFab {
    base: Base,
    icon: Option<IconSource>,
    expanded: bool,
}

impl ExtendedFab {
    /// Creates a button with a label.
    pub fn new(label: impl Into<Rc<str>>) -> Self {
        Self { base: Base::new(label.into()), icon: None, expanded: true }
    }

    base_setters!();

    /// Sets the icon in front of the label.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets whether the label is visible next to the icon. The default is `true`.
    ///
    /// A button without an icon always shows its label.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Adds the button to the interface.
    #[track_caller]
    pub fn show(mut self, ui: &mut Ui<'_>) {
        ui.component(|ui| match self.icon.take() {
            Some(icon) => self.build(ui, Some(|ui: &mut Ui<'_>| ui.icon(icon))),
            None => self.build(ui, None::<fn(&mut Ui<'_>)>),
        });
    }

    /// Adds the button with your own content instead of the icon. The label stays.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, icon: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, Some(icon)));
    }

    fn build(self, ui: &mut Ui<'_>, icon: Option<impl FnOnce(&mut Ui<'_>)>) {
        let motion = ui.theme().motion;
        let expanded = (self.expanded || icon.is_none()) as u8 as f32;
        let width = ui.animate(expanded, motion.fast_spatial);
        let alpha = ui.animate(expanded, motion.fast_effects);

        let label = self.base.label.clone();
        let Extended { metrics, leading, space, trailing } = self.base.size.extended();
        let side = metrics.size;
        self.base.show(ui, metrics, |ui, modifier| {
            let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
                let expanded = width.get();
                let mix = |from: f32, to: f32| from + (to - from) * expanded;
                let label = cx.len() - 1;
                let has_icon = label > 0;
                let icon = if has_icon { cx.measure(0, c.loose()).width } else { 0.0 };
                let start = mix((side - icon) / 2.0, leading);
                let before = if has_icon { start + icon + space } else { leading };
                let text = cx.measure(label, c.loose().shrink(before + trailing, 0.0));
                let own = cx.round(mix(side, (before + text.width + trailing).max(side)));
                let size = c.constrain(Size::new(own, side.max(text.height)));
                let margin = (size.width - own) / 2.0;
                let mut place = |child: usize, x: f32| {
                    let y = (size.height - cx.size(child).height) / 2.0;
                    cx.place_start(child, margin + x, y, size.width);
                };
                if has_icon {
                    place(0, start);
                }
                place(label, before);
                size
            };
            ui.layout(modifier, measure, |ui| {
                if let Some(icon) = icon {
                    ui.stack(Modifier::new(), icon);
                }
                Text::new(label).modifier(Modifier::new().alpha(alpha)).show(ui);
            });
        });
    }
}
