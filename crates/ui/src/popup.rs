use std::panic::Location;
use std::rc::Rc;

use material3_render::{Point, Rect, Size};

use crate::layout::{Align, Policy};
use crate::modifier::Modifier;
use crate::tree::{Core, NodeId};
use crate::ui::{Ui, site};

/// What is known when a [`Popup`] is placed. All bounds are in the window, in dp.
#[doc(alias = "PopupPositionProvider")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The bounds of the element that contains the popup.
    pub anchor: Rect,
    /// The part of the anchor that is not cut off, for example by a scrolling container.
    pub visible: Rect,
    /// The size of the window.
    pub window: Size,
    /// The part of the window that is not covered by system bars.
    pub area: Rect,
    /// The size of the popup. It is zero in [`Popup::max_size`].
    pub size: Size,
    /// Whether the layout runs from right to left.
    pub rtl: bool,
}

/// Content in front of everything else in the window, such as a menu or a dialog.
///
/// It is visible as long as it is added to the interface. Its place depends on the element that
/// contains it.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| true);
/// Stack::new().show(ui, |ui| {
///     ui.space(Modifier::new().square(48.0).background(Color::BLACK, 8.0));
///     if is_open.get() {
///         let below = |p: &Placement| Point::new(p.anchor.x0, p.anchor.y1 + 4.0);
///         let popup = Popup::new(below).on_dismiss(move || is_open.set(false));
///         popup.show(ui, Modifier::new().padding(12.0), |ui| {
///             let text = TextSpec::new("Rename", TextStyle::default());
///             ui.text_node(Modifier::new(), text, Color::BLACK);
///         });
///     }
/// });
/// # }
/// ```
pub struct Popup {
    pub(crate) place: Rc<dyn Fn(&Placement) -> Point>,
    pub(crate) modal: bool,
    pub(crate) inert: bool,
    pub(crate) fill: bool,
    pub(crate) max_size: Option<Rc<dyn Fn(&Placement) -> Size>>,
    pub(crate) spares_anchor: bool,
    pub(crate) is_hint: bool,
    pub(crate) on_dismiss: Option<Rc<dyn Fn()>>,
}

impl Popup {
    /// Creates a popup. `place` returns the position of its top left corner in the window, in dp.
    pub fn new(place: impl Fn(&Placement) -> Point + 'static) -> Self {
        Self {
            place: Rc::new(place),
            modal: false,
            inert: false,
            fill: false,
            max_size: None,
            spares_anchor: false,
            is_hint: false,
            on_dismiss: None,
        }
    }

    /// Creates a modal popup that covers the whole window, including the space behind system bars.
    pub fn window() -> Self {
        Self { fill: true, ..Self::new(|_| Point::ZERO).modal() }
    }

    /// Keeps input from everything behind the popup and holds the focus inside.
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    /// Sets whether the popup ignores input and is left out by screen readers. The default is
    /// `false`.
    pub fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// Limits the size to the result of `f`, in dp.
    ///
    /// By default a popup can fill the window except for the space covered by system bars.
    pub fn max_size(mut self, f: impl Fn(&Placement) -> Size + 'static) -> Self {
        self.max_size = Some(Rc::new(f));
        self
    }

    /// Does not call [`on_dismiss`](Self::on_dismiss) for a press on the element that contains the
    /// popup.
    pub fn spares_anchor(mut self) -> Self {
        self.spares_anchor = true;
        self
    }

    /// Makes the popup a mere hint, such as a tooltip.
    ///
    /// Going back dismisses it and still reaches what is behind it.
    pub fn hint(mut self) -> Self {
        self.is_hint = true;
        self
    }

    /// Calls `f` when the user presses outside of the popup or goes back.
    ///
    /// The popup does not disappear by itself, so `f` has to change the state that shows it.
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    /// Adds the popup to the interface. `modifier` applies to its content.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, modifier: Modifier, content: impl FnOnce(&mut Ui<'_>)) {
        ui.popup(site(Location::caller()), Rc::new(self), |ui| {
            ui.node(modifier, Policy::Box(Align::TOP_START, false), content);
        });
    }
}

impl Core {
    pub fn active_popups(&self) -> impl DoubleEndedIterator<Item = (NodeId, &Popup)> {
        self.popups.iter().filter_map(|&id| {
            let popup = self.get(id)?.popup.as_deref()?;
            (!popup.inert).then_some((id, popup))
        })
    }
}
