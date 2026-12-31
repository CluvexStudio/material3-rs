use material3_ui::{Hinge, Insets, Motion, Point, Rect, Size};

use crate::pane_resize::Resizer;
use crate::panes::{Float, HingePolicy, Pane, PaneLayout, PaneValue, Values};

pub(crate) const SPRING: Motion = Motion::spring(0.8, 380.0);
pub(crate) const LATE_SPRING: Motion = SPRING.delayed(0.041);

/// A width or a height of a pane. A number converts into [`Extent::Dp`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extent {
    /// A length in dp.
    Dp(f32),
    /// A part of the whole scaffold, from 0.0 to 1.0.
    Fraction(f32),
}

impl Extent {
    fn of(self, whole: f32) -> f32 {
        match self {
            Self::Dp(dp) => dp,
            Self::Fraction(fraction) => whole * fraction,
        }
    }
}

impl From<f32> for Extent {
    fn from(dp: f32) -> Self {
        Self::Dp(dp)
    }
}

pub(crate) type Rects = [Option<Rect>; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Places {
    pub rects: Rects,
    pub middle: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Cuts {
    pub columns: Vec<[f32; 2]>,
    pub row: Option<[f32; 2]>,
}

impl Cuts {
    pub fn new(hinges: &[Hinge], policy: HingePolicy, place: Rect, rtl: bool) -> Self {
        let mut cuts = Self::default();
        for hinge in hinges.iter().filter(|hinge| policy.avoids(hinge)) {
            let Rect { x0, y0, x1, y1 } = hinge.bounds;
            if !hinge.is_vertical() {
                let is_inside = y0 > place.y0 && y1 < place.y1;
                cuts.row = is_inside.then_some([y0 - place.y0, y1 - place.y0]).or(cuts.row);
            } else if rtl {
                cuts.columns.push([place.x1 - x1, place.x1 - x0]);
            } else {
                cuts.columns.push([x0 - place.x0, x1 - place.x0]);
            }
        }
        cuts.columns.sort_by(|a, b| a[0].total_cmp(&b[0]));
        cuts
    }
}

#[derive(Clone)]
pub(crate) struct Arrangement {
    pub order: [Pane; 3],
    pub layout: PaneLayout,
    pub wishes: [Option<[Extent; 2]>; 3],
    pub insets: Insets,
    pub resizers: [Option<Resizer>; 3],
    pub cuts: Cuts,
}

impl Arrangement {
    pub fn places(&self, values: &Values, size: Size, split: Option<(f32, bool)>) -> Places {
        let mut rects = [None; 3];
        let has_content = |pane: &Pane| self.wishes[*pane as usize].is_some();
        let side_by_side: Vec<Pane> = (self.order.into_iter().filter(has_content))
            .filter(|pane| values[*pane as usize] == PaneValue::Expanded)
            .collect();
        let split = split.filter(|_| side_by_side.len() == 2);
        let columns = match split {
            Some((at, moves)) => self.split(&side_by_side, size.width, at, moves),
            None if self.cuts.columns.is_empty() => {
                self.share(&side_by_side, [0.0, size.width], size.width)
            }
            None => self.beside_hinges(&side_by_side, size.width),
        };
        for &(pane, start, end) in &columns {
            let is_below = |other: &Pane| values[*other as usize] == PaneValue::Below(pane);
            let below = self.order.into_iter().filter(has_content).find(is_below);
            let mut bottom = size.height;
            if let Some(below) = below {
                let free = size.height - self.layout.row_gap;
                bottom = (free - self.wish(below, size).height).max(free / 2.0);
                let mut top = bottom + self.layout.row_gap;
                if let Some([from, to]) = self.cuts.row {
                    (bottom, top) = (from, to.max(from + self.layout.row_gap));
                }
                rects[below as usize] = Some(Rect::new(start, top, end, size.height));
            }
            rects[pane as usize] = Some(Rect::new(start, 0.0, end, bottom));
        }
        for pane in Pane::ALL.into_iter().filter(has_content) {
            if let PaneValue::Floating(float) = values[pane as usize] {
                rects[pane as usize] = Some(self.float(pane, float, size));
            }
        }
        let middle = split.map(|(at, _)| at).or(match columns[..] {
            [(_, _, end), (_, start, _)] => Some((end + start) / 2.0),
            _ => None,
        });
        Places { rects, middle }
    }

    fn wish(&self, pane: Pane, size: Size) -> Size {
        let [width, height] = self.wishes[pane as usize].unwrap_or([Extent::Dp(0.0); 2]);
        Size::new(width.of(size.width), height.of(size.height))
    }

    fn split(&self, panes: &[Pane], width: f32, at: f32, moves: bool) -> Vec<(Pane, f32, f32)> {
        let half = self.layout.column_gap / 2.0;
        if at <= half {
            vec![(panes[1], if moves { 2.0 * at } else { 0.0 }, width)]
        } else if at >= width - half {
            vec![(panes[0], 0.0, if moves { 2.0 * at - width } else { width })]
        } else {
            vec![(panes[0], 0.0, at - half), (panes[1], at + half, width)]
        }
    }

    fn beside_hinges(&self, panes: &[Pane], width: f32) -> Vec<(Pane, f32, f32)> {
        let (mut parts, mut start, mut end) = (Vec::new(), 0.0f32, width);
        for &[from, to] in &self.cuts.columns {
            if from <= start {
                start = start.max(to);
            } else if to >= end {
                end = end.min(from);
            } else {
                parts.push([start, from]);
                start = to.max(from + self.layout.column_gap);
            }
        }
        if start < end {
            parts.push([start, end]);
        }
        let is_wider = |a: [f32; 2], b: [f32; 2]| a[1] - a[0] > b[1] - b[0];
        match parts[..] {
            [all] => self.share(panes, all, width),
            [first, second] if panes.len() > 2 => {
                let at = if is_wider(first, second) { 2 } else { 1 };
                let (before, after) = panes.split_at(at);
                [self.share(before, first, width), self.share(after, second, width)].concat()
            }
            _ => panes.iter().zip(parts).map(|(pane, [from, to])| (*pane, from, to)).collect(),
        }
    }

    fn share(&self, panes: &[Pane], [from, to]: [f32; 2], whole: f32) -> Vec<(Pane, f32, f32)> {
        let gap = self.layout.column_gap;
        let free = to - from - gap * panes.len().saturating_sub(1) as f32;
        let wish = |pane: &Pane| self.wish(*pane, Size::new(whole, 0.0)).width;
        let sum: f32 = panes.iter().map(wish).sum();
        let first = panes.iter().min_by_key(|pane| **pane as usize).copied();
        let mut start = from;
        let place = |pane: &Pane| {
            let own = match wish(pane) {
                own if free < sum => own * free / sum,
                own if Some(*pane) == first => own + free - sum,
                own => own,
            };
            let place = (*pane, start, start + own);
            start += own + gap;
            place
        };
        panes.iter().map(place).collect()
    }

    fn float(&self, pane: Pane, float: Float, size: Size) -> Rect {
        let space = |bias: f32, before: f32, after: f32, whole: f32| {
            let start = if bias <= -1.0 { 0.0 } else { before };
            let end = if bias >= 1.0 { whole } else { whole - after };
            (start, (end - start).max(0.0))
        };
        let (insets, align) = (self.insets, float.align);
        let (left, width) = space(align.x, insets.start, insets.end, size.width);
        let (top, height) = space(align.y, insets.top, insets.bottom, size.height);
        let wish = self.wish(pane, size);
        let mut own = Size::new(wish.width.min(width), wish.height.min(height));
        if let Some(resizer) = self.resizers[pane as usize] {
            own = resizer.resize(float, own, Size::new(width, height), insets);
        }
        let x = left + (width - own.width) * (align.x + 1.0) / 2.0;
        let y = top + (height - own.height) * (align.y + 1.0) / 2.0;
        Rect::new(x, y, x + own.width, y + own.height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Start,
    End,
}

#[doc(alias = "PaneMotion")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    None,
    Stay,
    Enter(Side),
    EnterLate(Side),
    Exit(Side),
    FadeIn,
    FadeOut,
}

pub(crate) fn steps(order: [Pane; 3], before: &Values, after: &Values) -> [Step; 3] {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Hidden,
        Stays,
        Enters,
        Leaves,
        Floats(bool),
    }
    let kinds = order.map(|pane| {
        let (was, is) = (before[pane as usize], after[pane as usize]);
        let floats = [was, is].iter().any(|value| matches!(value, PaneValue::Floating(_)));
        match (was != PaneValue::Hidden, is != PaneValue::Hidden) {
            (false, false) => Kind::Hidden,
            (true, true) => Kind::Stays,
            (_, is) if floats => Kind::Floats(is),
            (_, true) => Kind::Enters,
            (_, false) => Kind::Leaves,
        }
    });
    let sides = |i: usize| (0..i, i + 1..3);

    let mut steps = kinds.map(|kind| match kind {
        Kind::Stays => Step::Stay,
        Kind::Floats(true) => Step::FadeIn,
        Kind::Floats(false) => Step::FadeOut,
        _ => Step::None,
    });
    for i in (0..3).filter(|i| kinds[*i] == Kind::Leaves) {
        let (start, end) = (&kinds[sides(i).0], &kinds[sides(i).1]);
        let is_empty =
            |side: &[Kind]| !side.contains(&Kind::Stays) && !side.contains(&Kind::Enters);
        steps[i] = if is_empty(end) {
            Step::Exit(Side::End)
        } else if is_empty(start) {
            Step::Exit(Side::Start)
        } else if !end.contains(&Kind::Stays) {
            Step::Exit(Side::End)
        } else if !start.contains(&Kind::Stays) {
            Step::Exit(Side::Start)
        } else {
            Step::FadeOut
        };
    }
    let exits = steps;
    for i in (0..3).filter(|i| kinds[*i] == Kind::Enters) {
        let (start, end) = sides(i);
        let is_free = |side: std::ops::Range<usize>, crossing: Side| {
            let crosses = exits[side.clone()].contains(&Step::Exit(crossing));
            !kinds[side].contains(&Kind::Stays) && !crosses
        };
        let (from_start, from_end) = (is_free(start, Side::End), is_free(end, Side::Start));
        let is_used = |side: Side| exits.contains(&Step::Exit(side));
        steps[i] = if from_end && !is_used(Side::End) {
            Step::Enter(Side::End)
        } else if from_start && !is_used(Side::Start) {
            Step::Enter(Side::Start)
        } else if from_end {
            Step::EnterLate(Side::End)
        } else if from_start {
            Step::EnterLate(Side::Start)
        } else {
            Step::FadeIn
        };
    }
    let mut by_pane = [Step::None; 3];
    for (pane, step) in order.into_iter().zip(steps) {
        by_pane[pane as usize] = step;
    }
    by_pane
}

pub(crate) struct Change<'a> {
    pub order: [Pane; 3],
    pub steps: [Step; 3],
    pub size: Size,
    pub values: [&'a Values; 2],
    pub rects: [&'a Rects; 2],
}

impl Change<'_> {
    pub fn shift(&self, pane: Pane) -> Point {
        let step = self.steps[pane as usize];
        let (side, enters) = match step {
            Step::Enter(side) | Step::EnterLate(side) => (side, true),
            Step::Exit(side) => (side, false),
            _ => return Point::ZERO,
        };
        let (values, rects) = (self.values[enters as usize], self.rects[enters as usize]);
        if let PaneValue::Below(above) = values[pane as usize]
            && self.steps[above as usize] == Step::Stay
            && let Some(rect) = rects[pane as usize]
        {
            return Point::new(0.0, self.size.height - rect.y0);
        }
        let mut order = self.order;
        if side == Side::Start {
            order.reverse();
        }
        let mut neighbor: Option<Rect> = None;
        for other in order {
            let Some(rect) = rects[other as usize] else { continue };
            match (self.steps[other as usize], enters) {
                (Step::Enter(s) | Step::EnterLate(s), true) | (Step::Exit(s), false)
                    if s == side =>
                {
                    let x = match side {
                        Side::Start => -neighbor.map_or(rect.x1, |next| next.x0),
                        Side::End => self.size.width - neighbor.map_or(rect.x0, |next| next.x1),
                    };
                    return Point::new(x, 0.0);
                }
                (Step::Stay, _)
                | (Step::Enter(_) | Step::EnterLate(_), true)
                | (Step::Exit(_), false) => neighbor = Some(rect),
                _ => {}
            }
        }
        Point::ZERO
    }
}
