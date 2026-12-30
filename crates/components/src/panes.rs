use material3_ui::{Align, Hinge, State, Ui};

use crate::theme::Material;
use crate::window_class::{HeightClass, WidthClass, WindowClass};

#[doc(alias = "ThreePaneScaffoldRole")]
#[doc(alias = "ListDetailPaneScaffoldRole")]
#[doc(alias = "SupportingPaneScaffoldRole")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pane {
    Primary,
    Secondary,
    Tertiary,
}

impl Pane {
    pub const LIST: Self = Self::Secondary;
    pub const DETAIL: Self = Self::Primary;
    pub const EXTRA: Self = Self::Tertiary;
    pub const MAIN: Self = Self::Primary;
    pub const SUPPORTING: Self = Self::Secondary;

    pub(crate) const ALL: [Self; 3] = [Self::Primary, Self::Secondary, Self::Tertiary];
}

#[doc(alias = "AdaptStrategy")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Adapt {
    #[default]
    Hide,
    #[doc(alias = "Reflow")]
    Below(Pane),
    #[doc(alias = "Levitate")]
    Float(Float),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Float {
    pub align: Align,
    pub modal: bool,
}

impl Float {
    pub const DIALOG: Self = Self { align: Align::CENTER, modal: true };
    pub const SHEET: Self = Self { align: Align::BOTTOM_CENTER, modal: false };
}

#[doc(alias = "PaneAdaptedValue")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PaneValue {
    Hidden,
    Expanded,
    Below(Pane),
    Floating(Float),
}

pub(crate) type Values = [PaneValue; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HingePolicy {
    AlwaysAvoid,
    #[default]
    AvoidSeparating,
    AvoidOccluding,
    NeverAvoid,
}

impl HingePolicy {
    pub(crate) fn avoids(self, hinge: &Hinge) -> bool {
        match self {
            Self::AlwaysAvoid => true,
            Self::AvoidSeparating => hinge.is_separating,
            Self::AvoidOccluding => hinge.is_occluding(),
            Self::NeverAvoid => false,
        }
    }
}

#[doc(alias = "PaneScaffoldDirective")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneLayout {
    pub columns: usize,
    pub column_gap: f32,
    pub rows: usize,
    pub row_gap: f32,
    pub pane_width: f32,
    pub pane_height: f32,
    #[doc(alias = "excludedBounds")]
    pub hinges: HingePolicy,
}

impl PaneLayout {
    const GAP: f32 = 24.0;

    #[doc(alias = "calculatePaneScaffoldDirective")]
    pub fn standard(window: WindowClass) -> Self {
        let (columns, pane_width) = match window.width {
            WidthClass::Compact | WidthClass::Medium => (1, 360.0),
            WidthClass::Expanded => (2, 360.0),
            WidthClass::Large | WidthClass::ExtraLarge => (3, 412.0),
        };
        let is_tall = columns == 1 && window.height == HeightClass::Expanded;
        let rows = if is_tall || window.is_tabletop { 2 } else { 1 };
        let gap = |parts: usize| if parts > 1 { Self::GAP } else { 0.0 };
        Self {
            columns,
            column_gap: gap(columns),
            rows,
            row_gap: gap(rows),
            pane_width,
            pane_height: 420.0,
            hinges: HingePolicy::default(),
        }
    }

    #[doc(alias = "calculatePaneScaffoldDirectiveWithTwoPanesOnMediumWidth")]
    pub fn dense(window: WindowClass) -> Self {
        let standard = Self::standard(window);
        if window.width != WidthClass::Medium {
            return standard;
        }
        let columns = Self { columns: 2, column_gap: Self::GAP, ..standard };
        if window.is_tabletop { columns } else { Self { rows: 1, row_gap: 0.0, ..columns } }
    }
}

#[doc(alias = "BackNavigationBehavior")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneBack {
    Latest,
    #[default]
    Layout,
    Pane,
    Content,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plan {
    pub order: [Pane; 3],
    pub adapt: [Adapt; 3],
    pub layout: PaneLayout,
    by_history: bool,
    back: PaneBack,
}

impl Plan {
    #[doc(alias = "calculateThreePaneScaffoldValue")]
    pub fn values(&self, history: &[Pane]) -> Values {
        let PaneLayout { columns, rows, .. } = self.layout;
        let last = history.len().saturating_sub(1);
        let history = if self.by_history { history } else { &history[last..] };
        let mut values: [Option<PaneValue>; 3] = [None; 3];
        let mut expanded = 0;
        let below = |adapt: &Adapt| matches!(adapt, Adapt::Below(_));
        let mut has_place_below = columns == 1 && rows > 1 && self.adapt.iter().any(below);

        if let Some(&current) = history.last()
            && let Adapt::Float(float) = self.adapt[current as usize]
        {
            values[current as usize] = Some(PaneValue::Floating(float));
        }
        for pane in history.iter().rev().copied().chain(Pane::ALL) {
            let is_free = expanded < columns;
            if !is_free && !has_place_below {
                break;
            }
            if values[pane as usize].is_some() {
                continue;
            }
            let above = match self.adapt[pane as usize] {
                Adapt::Below(above) if has_place_below => Some(above),
                _ => None,
            };
            let column = above.unwrap_or(pane);
            match values[column as usize] {
                None if matches!(self.adapt[column as usize], Adapt::Float(_)) => continue,
                None if is_free => {
                    values[column as usize] = Some(PaneValue::Expanded);
                    expanded += 1;
                }
                Some(PaneValue::Expanded) => {}
                _ => continue,
            }
            if let Some(above) = above {
                values[pane as usize] = Some(PaneValue::Below(above));
                has_place_below = false;
            }
        }
        values.map(|value| value.unwrap_or(PaneValue::Hidden))
    }
}

#[doc(alias = "ThreePaneScaffoldAdaptStrategies")]
#[must_use = "call `navigator` to use this"]
#[derive(Clone, Copy, Debug)]
pub struct Panes {
    start: Pane,
    order: [Pane; 3],
    adapt: [Adapt; 3],
    layout: fn(WindowClass) -> PaneLayout,
    by_history: bool,
    back: PaneBack,
}

impl Panes {
    fn new(start: Pane, order: [Pane; 3], adapt: [Adapt; 3]) -> Self {
        Self {
            start,
            order,
            adapt,
            layout: PaneLayout::standard,
            by_history: true,
            back: PaneBack::default(),
        }
    }

    #[doc(alias = "rememberListDetailPaneScaffoldNavigator")]
    pub fn list_detail() -> Self {
        let order = [Pane::LIST, Pane::DETAIL, Pane::EXTRA];
        Self::new(Pane::LIST, order, [Adapt::Hide; 3])
    }

    #[doc(alias = "rememberSupportingPaneScaffoldNavigator")]
    pub fn supporting() -> Self {
        let order = [Pane::MAIN, Pane::SUPPORTING, Pane::EXTRA];
        let panes = Self::new(Pane::MAIN, order, [Adapt::Hide; 3]);
        panes.adapt(Pane::SUPPORTING, Adapt::Below(Pane::MAIN))
    }

    pub fn order(mut self, order: [Pane; 3]) -> Self {
        self.order = order;
        self
    }

    pub fn adapt(mut self, pane: Pane, adapt: Adapt) -> Self {
        self.adapt[pane as usize] = adapt;
        self
    }

    pub fn layout(mut self, layout: fn(WindowClass) -> PaneLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn back(mut self, back: PaneBack) -> Self {
        self.back = back;
        self
    }

    #[doc(alias = "isDestinationHistoryAware")]
    pub fn by_importance(mut self) -> Self {
        self.by_history = false;
        self
    }

    #[track_caller]
    pub fn navigator<K: Clone + PartialEq + 'static>(self, ui: &mut Ui<'_>) -> PaneNavigator<K> {
        let start = self.start;
        self.navigator_from(ui, || vec![(start, None)])
    }

    #[doc(alias = "initialDestinationHistory")]
    #[track_caller]
    pub fn navigator_from<K: Clone + PartialEq + 'static>(
        self,
        ui: &mut Ui<'_>,
        history: impl FnOnce() -> Vec<(Pane, Option<K>)>,
    ) -> PaneNavigator<K> {
        ui.component(|ui| {
            let Self { start, order, adapt, layout, by_history, back } = self;
            let layout = layout(ui.window_class());
            let plan = Plan { order, adapt, layout, by_history, back };
            let current = ui.remember(|| plan);
            if current.peek() != plan {
                current.set(plan);
            }
            let mut is_new = false;
            let navigator = PaneNavigator {
                plan: current,
                history: ui.remember(|| {
                    is_new = true;
                    let history = history();
                    if history.is_empty() { vec![(start, None)] } else { history }
                }),
                contents: ui.remember(|| [const { None }; 3]),
            };
            if is_new {
                navigator.settle_contents();
            }
            navigator
        })
    }
}

#[doc(alias = "ThreePaneScaffoldNavigator")]
pub struct PaneNavigator<K: 'static = ()> {
    plan: State<Plan>,
    history: State<Vec<(Pane, Option<K>)>>,
    contents: State<[Option<K>; 3]>,
}

impl<K> Clone for PaneNavigator<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for PaneNavigator<K> {}

impl<K> PartialEq for PaneNavigator<K> {
    fn eq(&self, other: &Self) -> bool {
        self.history == other.history
    }
}

impl<K: Clone + PartialEq + 'static> PaneNavigator<K> {
    pub fn current(self) -> Pane {
        self.history.with(|history| history.last().expect("there always is one").0)
    }

    #[doc(alias = "contentKey")]
    pub fn content(self, pane: Pane) -> Option<K> {
        self.contents.with(|contents| contents[pane as usize].clone())
    }

    #[doc(alias = "scaffoldValue")]
    pub fn value(self, pane: Pane) -> PaneValue {
        self.values()[pane as usize]
    }

    pub fn is_visible(self, pane: Pane) -> bool {
        self.value(pane) != PaneValue::Hidden
    }

    #[doc(alias = "navigateTo")]
    pub fn go_to(self, pane: Pane, content: impl Into<Option<K>>) {
        let content = content.into();
        self.contents.update(|contents| contents[pane as usize] = content.clone());
        let next = (pane, content);
        if self.history.peek_with(|history| history.last() != Some(&next)) {
            self.history.update(|history| history.push(next));
        }
    }

    #[doc(alias = "navigateBack")]
    pub fn back(self) -> bool {
        let Some(index) = material3_ui::untracked(|| self.previous()) else { return false };
        self.history.update(|history| history.truncate(index + 1));
        self.settle_contents();
        true
    }

    pub fn can_go_back(self) -> bool {
        self.previous().is_some()
    }

    pub fn history(self) -> Vec<(Pane, Option<K>)> {
        self.history.get()
    }

    pub fn set_history(self, history: Vec<(Pane, Option<K>)>) {
        if !history.is_empty() {
            self.history.set(history);
            self.settle_contents();
        }
    }

    fn settle_contents(self) {
        let values = material3_ui::untracked(|| self.values());
        let mut contents = self.contents.peek();
        self.history.peek_with(|history| {
            for pane in Pane::ALL {
                let last = history.iter().rev().find(|(other, _)| *other == pane);
                if last.is_some() || values[pane as usize] != PaneValue::Hidden {
                    contents[pane as usize] = last.and_then(|(_, content)| content.clone());
                }
            }
        });
        self.contents.set(contents);
    }

    fn values_after(self, count: usize) -> Values {
        let panes: Vec<_> =
            self.history.with(|h| h[..count].iter().map(|(pane, _)| *pane).collect());
        self.plan.with(|plan| plan.values(&panes))
    }

    fn values(self) -> Values {
        self.values_after(self.history.with(Vec::len))
    }

    fn previous(self) -> Option<usize> {
        let back = self.plan.with(|plan| plan.back);
        let now = self.values();
        self.history.with(|history| {
            let (last, before) = history.split_last()?;
            (0..before.len()).rev().find(|&i| match back {
                PaneBack::Latest => true,
                PaneBack::Layout => self.values_after(i + 1) != now,
                PaneBack::Pane => before[i].0 != last.0,
                PaneBack::Content => before[i].1 != last.1 || self.values_after(i + 1) != now,
            })
        })
    }
}

pub(crate) trait Route {
    fn plan(&self) -> Plan;
    fn current(&self) -> Pane;
    fn values(&self) -> Values;
    fn previous(&self) -> Option<Values>;
    fn has_been_to(&self, pane: Pane) -> bool;
    fn back(&self);
}

impl<K: Clone + PartialEq + 'static> Route for PaneNavigator<K> {
    fn plan(&self) -> Plan {
        self.plan.get()
    }

    fn current(&self) -> Pane {
        PaneNavigator::current(*self)
    }

    fn values(&self) -> Values {
        PaneNavigator::values(*self)
    }

    fn previous(&self) -> Option<Values> {
        PaneNavigator::previous(*self).map(|index| self.values_after(index + 1))
    }

    fn has_been_to(&self, pane: Pane) -> bool {
        self.history.with(|history| history.iter().any(|(other, _)| *other == pane))
    }

    fn back(&self) {
        PaneNavigator::back(*self);
    }
}
