use material3_ui::{
    Anim, Axis, Drag, MeasureCx, Motion, NestedScroll, ScrollSource, State, Ui, Val, momentum,
};

use crate::theme::Material;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Pinned,
    EnterAlways,
    ExitUntilCollapsed,
    ExitAlways,
}

/// The way in which a bar reacts when the content of the screen scrolls.
///
/// A bar in a [`Scaffold`](crate::Scaffold) follows the content by itself. In other layouts, hand
/// the value to [`Modifier::nested_scroll`](material3_ui::Modifier::nested_scroll) of a node around
/// the content.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let scroll = BarScroll::enter_always(ui);
/// Scaffold::new()
///     .top_bar(|ui| TopAppBar::small("Lakes").scroll(scroll).show(ui))
///     .show(ui, |ui| {
///         LazyList::column(50).show(ui, |ui, i| ListItem::new(format!("Lake {i}")).show(ui));
///     });
/// # }
/// ```
#[doc(alias = "TopAppBarScrollBehavior")]
#[doc(alias = "BottomAppBarScrollBehavior")]
#[doc(alias = "FloatingToolbarScrollBehavior")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarScroll {
    kind: Kind,
    collapsed: Anim<f32>,
    range: State<f32>,
    content: State<f32>,
    enabled: State<bool>,
    reversed: bool,
    settling: Motion,
}

impl BarScroll {
    /// The bar stays. Only its color changes while content is behind it.
    #[doc(alias = "pinnedScrollBehavior")]
    #[track_caller]
    pub fn pinned(ui: &mut Ui<'_>) -> Self {
        Self::new(ui, Kind::Pinned)
    }

    /// The bar leaves when the content scrolls down and returns as soon as it scrolls up.
    #[doc(alias = "enterAlwaysScrollBehavior")]
    #[track_caller]
    pub fn enter_always(ui: &mut Ui<'_>) -> Self {
        Self::new(ui, Kind::EnterAlways)
    }

    /// The bar collapses when the content scrolls down and returns when the content is back at its
    /// top.
    #[doc(alias = "exitUntilCollapsedScrollBehavior")]
    #[track_caller]
    pub fn exit_until_collapsed(ui: &mut Ui<'_>) -> Self {
        Self::new(ui, Kind::ExitUntilCollapsed)
    }

    /// The bar moves away together with the content and returns with it, for bars at the bottom.
    #[doc(alias = "exitAlwaysScrollBehavior")]
    #[track_caller]
    pub fn exit_always(ui: &mut Ui<'_>) -> Self {
        Self::new(ui, Kind::ExitAlways)
    }

    #[track_caller]
    fn new(ui: &mut Ui<'_>, kind: Kind) -> Self {
        let motion = ui.theme().motion;
        ui.component(|ui| Self {
            kind,
            collapsed: ui.anim(0.0),
            range: ui.remember(|| 0.0),
            content: ui.remember(|| 0.0),
            enabled: ui.remember(|| true),
            reversed: false,
            settling: match kind {
                Kind::ExitAlways => motion.fast_spatial,
                _ => motion.default_effects,
            },
        })
    }

    /// Adapts the behavior to content that starts at the bottom, such as a chat.
    #[doc(alias = "reverseLayout")]
    pub fn reversed(self) -> Self {
        Self { reversed: true, ..self }
    }

    /// Returns how much of the bar is hidden, from 0.0 for nothing to 1.0.
    #[doc(alias = "collapsedFraction")]
    pub fn collapsed(self) -> f32 {
        self.collapsed.get().clamp(0.0, 1.0)
    }

    /// Returns whether content is behind the bar.
    #[doc(alias = "overlappedFraction")]
    pub fn is_over_content(self) -> bool {
        self.content.get().abs() > 0.5
    }

    /// Shows the whole bar with an animation.
    pub fn expand(self) {
        self.collapsed.animate_to(0.0, self.settling);
    }

    /// Hides the bar with an animation. A [`pinned`](Self::pinned) bar stays.
    pub fn collapse(self) {
        if !self.is_pinned() {
            self.collapsed.animate_to(1.0, self.settling);
        }
    }

    /// Sets whether the bar reacts to scrolling. The default is `true`.
    #[doc(alias = "canScroll")]
    pub fn set_enabled(self, enabled: bool) {
        self.enabled.set(enabled);
    }

    pub(crate) fn is_pinned(self) -> bool {
        self.kind == Kind::Pinned
    }

    pub(crate) fn is_gone(self) -> Val<bool> {
        Val::new(move || self.collapsed() == 1.0)
    }

    pub(crate) fn hide(self, cx: &MeasureCx<'_>, range: f32) -> f32 {
        if !cx.is_intrinsic() {
            self.range.set(range);
        }
        cx.round(self.collapsed() * range)
    }

    pub(crate) fn hidden(self) -> f32 {
        self.collapsed.peek().clamp(0.0, 1.0) * self.range.peek()
    }

    pub(crate) fn set_range(self, range: f32) {
        self.range.set(range);
    }

    pub(crate) fn shift(self, by: f32) -> f32 {
        let (from, range) = (self.collapsed.peek(), self.range.peek());
        if by == 0.0 || range <= 0.0 || self.is_pinned() || !self.enabled.peek() {
            return 0.0;
        }
        let to = from + by / range;
        let end = to.clamp(0.0, 1.0);
        if end != from {
            self.collapsed.snap_to(end);
        }
        if end == to { by } else { (end - from) * range }
    }

    pub(crate) fn settle(self, velocity: f32) -> bool {
        let (at, range) = (self.collapsed.peek(), self.range.peek());
        if at <= 0.0 || at >= 1.0 || range <= 0.0 {
            return false;
        }
        let leaves = at + momentum(velocity) / range >= 0.5;
        self.collapsed.fling_to(leaves as u8 as f32, velocity / range, self.settling);
        true
    }

    pub(crate) fn drag(self, axis: Axis, sign: impl Into<Val<f32>>) -> Drag {
        let sign = sign.into();
        let outwards = move |by| sign.get() * axis.of(by);
        let end = outwards.clone();
        Drag::new(axis, move |e| _ = self.shift(outwards(e.delta)))
            .on_end(move |velocity| _ = self.settle(end(velocity)))
    }
}

impl NestedScroll for BarScroll {
    fn pre_scroll(&self, axis: Axis, delta: f32, _: ScrollSource) -> f32 {
        let used = match (axis, self.kind) {
            (Axis::Vertical, Kind::EnterAlways) => self.shift(delta),
            (Axis::Vertical, Kind::ExitUntilCollapsed) => self.shift(delta.max(0.0)),
            _ => 0.0,
        };
        if self.reversed { 0.0 } else { used }
    }

    fn post_scroll(&self, axis: Axis, consumed: f32, left: f32, _: ScrollSource) -> f32 {
        if axis != Axis::Vertical || !self.enabled.peek() {
            return 0.0;
        }
        self.content.set(if left < 0.0 { 0.0 } else { self.content.peek() + consumed });
        match self.kind {
            Kind::ExitUntilCollapsed => self.shift(left.min(0.0)),
            Kind::ExitAlways => {
                self.shift(consumed + left.min(0.0));
                0.0
            }
            _ => 0.0,
        }
    }

    fn post_fling(&self, axis: Axis, left: f32) -> f32 {
        if axis == Axis::Vertical && self.settle(left) { left } else { 0.0 }
    }
}

const THRESHOLD: f32 = 40.0;

/// A connection between scrolling and a state that says whether something is expanded.
///
/// The state becomes `false` when the content scrolls down and `true` when it scrolls up. This
/// suits a [`FloatingToolbar`](crate::FloatingToolbar) or an [`ExtendedFab`](crate::ExtendedFab).
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// use std::rc::Rc;
/// # fn example(ui: &mut Ui<'_>) {
///
/// let is_expanded = ui.remember(|| true);
/// let collapse = CollapseOnScroll::new(ui, is_expanded);
/// let modifier = Modifier::new().fill().nested_scroll(Rc::new(collapse));
/// ui.stack(modifier, |ui| {
///     LazyList::column(50).show(ui, |ui, i| ListItem::new(format!("Note {i}")).show(ui));
///     FloatingToolbar::horizontal().expanded(is_expanded.get()).show(ui, |ui| {
///         IconButton::standard(icons::EDIT, "Edit").show(ui);
///     });
/// });
/// # }
/// ```
#[doc(alias = "floatingToolbarVerticalNestedScroll")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollapseOnScroll {
    expanded: State<bool>,
    travelled: State<f32>,
    threshold: f32,
    reversed: bool,
}

impl CollapseOnScroll {
    /// Creates a connection that changes `expanded`.
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>, expanded: State<bool>) -> Self {
        Self { expanded, travelled: ui.remember(|| 0.0), threshold: THRESHOLD, reversed: false }
    }

    /// Sets how far the content has to scroll in one direction in dp. The default is 40 dp.
    pub fn threshold(self, threshold: f32) -> Self {
        Self { threshold, ..self }
    }

    /// Exchanges the directions, for content that starts at the bottom, such as a chat.
    #[doc(alias = "reverseLayout")]
    pub fn reversed(self) -> Self {
        Self { reversed: true, ..self }
    }
}

impl NestedScroll for CollapseOnScroll {
    fn post_scroll(&self, axis: Axis, consumed: f32, _: f32, _: ScrollSource) -> f32 {
        if axis == Axis::Vertical && consumed != 0.0 {
            let expand = (consumed < 0.0) != self.reversed;
            let changes = expand != self.expanded.peek();
            let travelled = if changes { self.travelled.peek() + consumed.abs() } else { 0.0 };
            self.travelled.set(travelled);
            if changes && travelled >= self.threshold {
                self.travelled.set(0.0);
                self.expanded.set(expand);
            }
        }
        0.0
    }
}
