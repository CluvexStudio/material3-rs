use std::f32::consts::{FRAC_PI_4, SQRT_2};
use std::rc::Rc;

use material3_render::{Affine, Brush, Color, Point, Radii, Rect};

use crate::canvas::Canvas;
use crate::input::{Click, Drag, edit_text};
use crate::modifier::Modifier;
use crate::popup::{Placement, Popup};
use crate::semantics::Semantics;
use crate::text_input::{Command, TextInput};
use crate::ui::Ui;

const HANDLE: f32 = 25.0;
const TARGET: f32 = 40.0;
const OUT_OF_SIGHT: Point = Point::new(-10_000.0, -10_000.0);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tools {
    pub touch: bool,
    pub caret: bool,
    pub busy: Option<Busy>,
    pub menu: Option<MenuAt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Busy {
    Text,
    Handle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MenuAt {
    Selection,
    Caret,
    Pointer(Point),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum End {
    Caret,
    Anchor,
    Focus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Left,
    Middle,
    Right,
}

/// The menu with the actions for text, which [`Ui::provide`] sets for all text inputs inside.
///
/// The function shows a menu near [`TextActions::target`]. Without it, text inputs have no menu.
#[derive(Clone, Copy)]
pub struct TextMenu(pub fn(&mut Ui<'_>, &TextActions));

impl PartialEq for TextMenu {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// The actions of a [`TextMenu`] for the text input that it belongs to.
#[derive(Clone)]
pub struct TextActions {
    input: Rc<TextInput>,
    at: MenuAt,
}

impl TextActions {
    /// Returns whether the menu was opened with a mouse instead of a finger.
    pub fn is_for_mouse(&self) -> bool {
        matches!(self.at, MenuAt::Pointer(_))
    }

    /// Returns whether there is a selection that can be cut.
    pub fn can_cut(&self) -> bool {
        self.can_copy() && !self.input.read_only
    }

    /// Returns whether there is a selection that can be copied. Passwords cannot be.
    pub fn can_copy(&self) -> bool {
        self.input.mask.is_none() && self.input.has_selection()
    }

    /// Returns whether the clipboard has a text and the text can be edited.
    pub fn can_paste(&self) -> bool {
        !self.input.read_only && crate::text_input::can_paste()
    }

    /// Returns whether a part of the text is not selected.
    pub fn can_select_all(&self) -> bool {
        !self.input.is_all_selected()
    }

    /// Moves the selected text to the clipboard.
    pub fn cut(&self) {
        self.run(Command::Cut);
    }

    /// Copies the selected text to the clipboard.
    pub fn copy(&self) {
        self.run(Command::Copy);
    }

    /// Replaces the selection with the text of the clipboard.
    pub fn paste(&self) {
        self.run(Command::Paste);
    }

    /// Selects the whole text.
    pub fn select_all(&self) {
        self.run(Command::SelectAll);
    }

    /// Closes the menu.
    pub fn close(&self) {
        self.input.close_menu();
    }

    fn run(&self, command: Command) {
        edit_text(&self.input, command);
    }

    /// Returns the bounds in the window that the menu should stay clear of, in dp.
    ///
    /// `None` means that the selection is out of view.
    pub fn target(&self, placement: &Placement) -> Option<Rect> {
        let origin = placement.anchor.origin();
        if let MenuAt::Pointer(at) = self.at {
            return Some(Rect::from_origin_size(origin + at, material3_render::Size::ZERO));
        }
        let text = self.input.selection_bounds().translate(origin);
        let seen = text.intersect(&placement.visible.expand(1.0));
        let in_view = seen.width() >= 0.0 && seen.height() > 0.0;
        in_view.then_some(Rect { y1: seen.y1 + HANDLE, ..seen })
    }
}

pub(crate) fn show(ui: &mut Ui<'_>, input: Rc<TextInput>) {
    ui.scope(move |ui| {
        let tools = input.state.tools.get();
        let needed = tools.touch || tools.menu.is_some();
        if !needed || tools.busy == Some(Busy::Text) || !input.interaction.is_focused() {
            return;
        }
        let selected = input.has_selection();
        if tools.touch && selected {
            for end in [End::Anchor, End::Focus] {
                ui.key(end, |ui| handle(ui, &input, end));
            }
        } else if tools.touch && tools.caret && !input.read_only {
            handle(ui, &input, End::Caret);
        }
        let at = tools.menu.filter(|at| match at {
            MenuAt::Selection => selected,
            MenuAt::Caret => !selected,
            MenuAt::Pointer(_) => true,
        });
        if let Some(at) = at
            && tools.busy.is_none()
            && let Some(menu) = ui.local::<TextMenu>()
        {
            let actions = TextActions { input: input.clone(), at };
            let closing = actions.clone();
            ui.on_back(true, move || closing.close());
            (menu.0)(ui, &actions);
        }
    });
}

fn handle(ui: &mut Ui<'_>, input: &Rc<TextInput>, end: End) {
    let field = input.clone();
    let place = move |placement: &Placement| {
        let (tip, side) = field.tip(end);
        let mut tip = tip + placement.anchor.origin();
        let visible = placement.visible.expand(1.0);
        if !visible.contains(tip) {
            if field.state.tools.peek().busy.is_none() {
                return OUT_OF_SIGHT;
            }
            tip.x = tip.x.min(visible.x1).max(visible.x0);
            tip.y = tip.y.min(visible.y1).max(visible.y0);
        }
        let hangs = match side {
            Side::Left => TARGET,
            Side::Middle => TARGET / 2.0,
            Side::Right => 0.0,
        };
        Point::new(tip.x - hangs, tip.y)
    };
    let run = |command| {
        let input = input.clone();
        move || edit_text(&input, command)
    };
    let (grab, release) = (run(Command::Grab(end)), run(Command::Release));
    let field = input.clone();
    let drag = Drag::new(None, move |event| edit_text(&field, Command::Pull(event.delta)))
        .on_start(move |_| grab())
        .on_end(move |_| release());
    let field = input.clone();
    let mut modifier =
        Modifier::new().square(TARGET).semantics(Semantics::hidden()).draggable(drag).draw_behind(
            move |canvas| {
                let color = field.handle_color.as_ref().unwrap_or(&field.caret_color).get();
                draw(canvas, field.tip(end).1, color);
            },
        );
    if end == End::Caret {
        let click = Click::new(ui.interaction(), run(Command::ToggleMenu)).focusable(false);
        modifier = modifier.click(click);
    }
    Popup::new(place).show(ui, modifier, |_| ());
}

fn draw(canvas: &mut Canvas<'_>, side: Side, color: Color) {
    let brush = Brush::Solid(color);
    let r = HANDLE / 2.0;
    let square = Rect::new(0.0, 0.0, HANDLE, HANDLE);
    match side {
        Side::Left => {
            let square = square.translate(Point::new(TARGET - HANDLE, 0.0));
            canvas.fill_rrect(square, Radii([r, 0.0, r, r]), &brush);
        }
        Side::Right => canvas.fill_rrect(square, Radii([0.0, r, r, r]), &brush),
        Side::Middle => canvas.scoped(|canvas| {
            let side = HANDLE * 2.0 / (1.0 + SQRT_2);
            let r = side / 2.0;
            canvas.transform(Affine::translate(TARGET / 2.0, 0.0) * Affine::rotate(FRAC_PI_4));
            let square = Rect::new(0.0, 0.0, side, side);
            canvas.fill_rrect(square, Radii([0.0, r, r, r]), &brush);
        }),
    }
}
