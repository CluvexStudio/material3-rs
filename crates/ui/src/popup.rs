use std::panic::Location;
use std::rc::Rc;

use material3_render::{Point, Rect, Size};

use crate::layout::{Align, Policy};
use crate::modifier::Modifier;
use crate::tree::{Core, NodeId};
use crate::ui::{Ui, site};

#[doc(alias = "PopupPositionProvider")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub anchor: Rect,
    pub visible: Rect,
    pub window: Size,
    pub area: Rect,
    pub size: Size,
    pub rtl: bool,
}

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

    pub fn window() -> Self {
        Self { fill: true, ..Self::new(|_| Point::ZERO).modal() }
    }

    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    pub fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    pub fn max_size(mut self, f: impl Fn(&Placement) -> Size + 'static) -> Self {
        self.max_size = Some(Rc::new(f));
        self
    }

    pub fn spares_anchor(mut self) -> Self {
        self.spares_anchor = true;
        self
    }

    pub fn hint(mut self) -> Self {
        self.is_hint = true;
        self
    }

    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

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
