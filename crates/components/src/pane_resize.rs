use std::ops::{Bound, RangeBounds};

use material3_locale::Label;
use material3_ui::{
    Align, Anim, Axis, Click, Color, Constraints, CursorIcon, Drag, Insets, Interaction, Key,
    MeasureCx, Modifier, Motion, Rect, Role, Semantics, Size, Stack, State, Ui, Val, untracked,
};

use crate::bottom_sheet::handle_bar;
use crate::drag_handle::{DragHandleStyles, bar, touch_area};
use crate::panes::Float;
use crate::surface::Surface;
use crate::theme::Material;

const HANDLE_HEIGHT: f32 = 48.0;
const HANDLE_WIDTH: f32 = 24.0;
const KEY_STEP: f32 = 16.0;
const SAME: f32 = 0.5;

const HANDLE: u32 = 0;
const CONTENT: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    min: Option<f32>,
    max: Option<f32>,
}

impl Limits {
    pub fn new(range: impl RangeBounds<f32>) -> Self {
        let value = |bound: Bound<&f32>| match bound {
            Bound::Included(value) | Bound::Excluded(value) => Some(*value),
            Bound::Unbounded => None,
        };
        Self { min: value(range.start_bound()), max: value(range.end_bound()) }
    }
}

#[doc(alias = "DockedEdge")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Top,
    Bottom,
    Start,
    End,
}

impl Edge {
    pub fn of(Float { align, .. }: Float) -> Option<Self> {
        match align {
            Align { y, .. } if y <= -1.0 => Some(Self::Top),
            Align { y, .. } if y >= 1.0 => Some(Self::Bottom),
            Align { x, .. } if x <= -1.0 => Some(Self::Start),
            Align { x, .. } if x >= 1.0 => Some(Self::End),
            _ => None,
        }
    }

    fn axis(self) -> Axis {
        if matches!(self, Self::Top | Self::Bottom) { Axis::Vertical } else { Axis::Horizontal }
    }

    fn inset(self, insets: Insets) -> f32 {
        match self {
            Self::Top => insets.top,
            Self::Bottom => insets.bottom,
            Self::Start => insets.start,
            Self::End => insets.end,
        }
    }

    fn sign(self, is_rtl: bool) -> f32 {
        let is_at_origin = match self {
            Self::Top => true,
            Self::Bottom => false,
            Self::Start => !is_rtl,
            Self::End => is_rtl,
        };
        if is_at_origin { 1.0 } else { -1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Amount {
    #[default]
    Part,
    Most,
    Least,
}

impl Amount {
    const ALL: [Self; 3] = [Self::Part, Self::Most, Self::Least];
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Measured {
    wish: f32,
    min: f32,
    max: f32,
}

#[doc(alias = "DragToResizeState")]
#[derive(Clone, Copy)]
pub(crate) struct Resizer {
    limits: Limits,
    amount: State<Amount>,
    part: State<Option<f32>>,
    at: Anim<f32>,
    moves: State<bool>,
    measured: State<Measured>,
}

impl Resizer {
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>, limits: Limits) -> Self {
        ui.component(|ui| Self {
            limits,
            amount: ui.remember(Amount::default),
            part: ui.remember(|| None),
            at: ui.anim(0.0),
            moves: ui.remember(|| false),
            measured: ui.remember(Measured::default),
        })
    }

    pub fn resize(self, float: Float, wish: Size, room: Size, insets: Insets) -> Size {
        let Some(edge) = Edge::of(float) else { return wish };
        let axis = edge.axis();
        let room = axis.main(room);
        let least = self.limits.min.unwrap_or_else(|| HANDLE_HEIGHT + edge.inset(insets));
        let min = least.min(room);
        let max = self.limits.max.unwrap_or(room).min(room).max(min);
        self.measured.set(Measured { wish: axis.main(wish), min, max });
        axis.size(self.size(), axis.cross(wish))
    }

    fn size(self) -> f32 {
        let Measured { min, max, .. } = self.measured.get();
        if self.moves.get() {
            return self.at.get().min(max).max(min);
        }
        self.size_of(self.amount.get())
    }

    fn size_of(self, amount: Amount) -> f32 {
        let Measured { wish, min, max } = self.measured.get();
        match amount {
            Amount::Part => self.part.get().unwrap_or(wish).min(max).max(min),
            Amount::Most => max,
            Amount::Least => min,
        }
    }

    fn amount_of(self, size: f32) -> Amount {
        let Measured { min, max, .. } = self.measured.get();
        if size >= max - SAME {
            Amount::Most
        } else if size <= min + SAME {
            Amount::Least
        } else {
            Amount::Part
        }
    }

    fn next(self) -> Amount {
        let now = self.size();
        let amount = self.amount_of(now);
        let first = Amount::ALL.into_iter().position(|a| a == amount).expect("it is one of them");
        (1..3)
            .map(|i| Amount::ALL[(first + i) % 3])
            .find(|next| (self.size_of(*next) - now).abs() > SAME)
            .unwrap_or(amount)
    }

    fn start(self) -> f32 {
        let now = untracked(|| self.size());
        self.at.snap_to(now);
        self.moves.set(true);
        now
    }

    fn rest(self, size: f32) {
        let amount = untracked(|| self.amount_of(size));
        if amount == Amount::Part {
            self.part.set(Some(size));
        }
        self.amount.set(amount);
        self.moves.set(false);
    }

    fn click(self) {
        let (next, size) = untracked(|| {
            let next = self.next();
            (next, self.size_of(next))
        });
        self.start();
        self.amount.set(next);
        self.at.animate_to_then(size, Motion::DEFAULT, move || self.moves.set(false));
    }

    pub fn show(
        self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        edge: Option<Edge>,
        styles: Option<DragHandleStyles>,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let size = c.max();
            let mut rest = Rect::new(0.0, 0.0, size.width, size.height);
            if let (Some(handle), Some(edge)) = (cx.find(HANDLE), edge) {
                let own = cx.measure(handle, c.loose());
                let middle = (size.height - own.height) / 2.0;
                let beside = (HANDLE_WIDTH - own.width) / 2.0;
                let (x, y) = match edge {
                    Edge::Top => (0.0, size.height - own.height),
                    Edge::Bottom => (0.0, 0.0),
                    Edge::Start => (size.width - HANDLE_WIDTH + beside, middle),
                    Edge::End => (beside, middle),
                };
                cx.place_start(handle, x, y, size.width);
                match edge {
                    Edge::Top => rest.y1 -= own.height,
                    Edge::Bottom => rest.y0 += own.height,
                    Edge::Start => rest.x1 -= HANDLE_WIDTH,
                    Edge::End => rest.x0 += HANDLE_WIDTH,
                }
            }
            let content = cx.find(CONTENT).expect("content is always there");
            let own = Size::new(rest.width().max(0.0), rest.height().max(0.0));
            cx.measure(content, Constraints::fixed(own));
            cx.place_start(content, rest.x0, rest.y0, size.width);
            size
        };
        ui.layout(modifier, measure, |ui| {
            if let Some(edge) = edge {
                ui.key(edge as u32, |ui| self.handle(ui, edge, styles));
            }
            ui.stack(Modifier::new().layout_id(CONTENT), content);
        });
    }

    fn handle(self, ui: &mut Ui<'_>, edge: Edge, styles: Option<DragHandleStyles>) {
        ui.on_dispose(move || self.moves.set(false));

        let name = ui.label(Label::BottomSheetDragHandleDescription);
        let states = [Label::PanePartiallyExpanded, Label::PaneExpanded, Label::PaneCollapsed];
        let actions = [Label::PaneExpandPartially, Label::PaneExpand, Label::PaneCollapse];
        let [states, actions] = [states, actions].map(|all| all.map(|label| ui.label(label)));
        let now = ui.derive(move || (self.amount_of(self.size()), self.next()));
        let semantics = Val::new(move || {
            let (now, next) = now.get();
            Semantics::role(Role::Button)
                .label(name)
                .value(states[now as usize])
                .description(actions[next as usize])
        });

        let (axis, sign) = (edge.axis(), edge.sign(ui.is_rtl()));
        let interaction = ui.interaction();
        let finger = ui.remember(|| 0.0);
        let drag = Drag::new(axis, move |event| {
            finger.update(|at| *at += sign * axis.of(event.delta));
            self.at.snap_to(finger.peek());
        });
        let drag = drag
            .interaction(interaction)
            .on_start(move |_| finger.set(self.start()))
            .on_end(move |_| self.rest(untracked(|| self.size())));

        let keys = move |modifier: Modifier| {
            modifier.on_key(move |event| {
                let Measured { min, max, .. } = self.measured.peek();
                let now = untracked(|| self.size());
                let size = match (axis, event.key) {
                    (Axis::Vertical, Key::Down) | (Axis::Horizontal, Key::Right) => {
                        now + sign * KEY_STEP
                    }
                    (Axis::Vertical, Key::Up) | (Axis::Horizontal, Key::Left) => {
                        now - sign * KEY_STEP
                    }
                    (_, Key::Home) => min,
                    (_, Key::End) => max,
                    _ => return false,
                };
                if event.pressed {
                    self.rest(size.min(max).max(min));
                }
                true
            })
        };

        let modifier = Modifier::new().layout_id(HANDLE).semantics(semantics);
        if axis == Axis::Vertical {
            self.wide_handle(ui, keys(modifier.draggable(drag)), interaction);
        } else {
            let styles = styles.unwrap_or_else(|| DragHandleStyles::new(&ui.theme()));
            let modifier = keys(touch_area(modifier.z_index(1.0), interaction).draggable(drag));
            let click = Click::new(interaction, move || self.click());
            bar(ui, modifier.click(click), styles, interaction);
        }
    }

    fn wide_handle(self, ui: &mut Ui<'_>, modifier: Modifier, interaction: Interaction) {
        let surface = Surface::new()
            .modifier(modifier.cursor(CursorIcon::ResizeVertical).fill_width())
            .color(Color::TRANSPARENT)
            .interaction(interaction)
            .on_click(move || self.click());
        let (modifier, _) = surface.decorate(ui);
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, handle_bar);
    }
}
