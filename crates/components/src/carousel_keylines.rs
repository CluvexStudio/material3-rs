use std::ops::Range;

const ANCHOR: f32 = 10.0;
const MEDIUM_FLEX: f32 = 0.1;
const MEDIUM_TO_LARGE: f32 = 0.85;
const TOLERANCE: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    MultiBrowse(f32),
    Uncontained(f32),
    Hero { size: Option<f32>, centered: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub kind: Kind,
    pub count: usize,
    pub space: f32,
    pub spacing: f32,
    pub padding: (f32, f32),
    pub small: (f32, f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arrangement {
    pub larges: usize,
    pub mediums: usize,
    pub smalls: usize,
    pub large: f32,
    pub medium: f32,
    pub small: f32,
}

impl Arrangement {
    pub fn fit(self, space: f32, spacing: f32, small: (f32, f32)) -> Self {
        let [larges, mediums, smalls] = [self.larges, self.mediums, self.smalls].map(|n| n as f32);
        let space = space - (larges + mediums + smalls - 1.0) * spacing;
        let left = space - self.large * larges - self.medium * mediums - self.small * smalls;
        let small = if self.smalls > 0 {
            (self.small + left / smalls).clamp(small.0, small.1)
        } else {
            0.0
        };
        let mut large = (space - (smalls + mediums / 2.0) * small) / (larges + mediums / 2.0);
        let mut medium = (large + small) / 2.0;
        if self.mediums > 0 {
            let flex = (medium * MEDIUM_FLEX * mediums).max(0.0);
            let moved = ((self.large - large) * larges).clamp(-flex, flex);
            medium -= moved / mediums;
            large += moved / larges;
        }
        Self { large, medium, small, ..self }
    }

    fn count(&self) -> usize {
        self.larges + self.mediums + self.smalls
    }

    fn cost(&self, large: f32) -> Option<f32> {
        let in_order = self.smalls == 0
            || (self.large > self.small
                && (self.mediums == 0 || (self.large > self.medium && self.medium > self.small)));
        in_order.then(|| (self.large - large).abs())
    }
}

impl Plan {
    fn best(&self, candidates: impl Iterator<Item = Arrangement>) -> Arrangement {
        let fit = |(ideal, rank): (Arrangement, u32)| {
            let arrangement = ideal.fit(self.space, self.spacing, self.small);
            Some((arrangement.cost(ideal.large)? * rank as f32, arrangement))
        };
        let best = candidates.zip(1..).filter_map(fit).min_by(|(a, _), (b, _)| a.total_cmp(b));
        let one = Arrangement { larges: 1, large: self.space, ..Arrangement::default() };
        best.map_or(one, |(_, best)| best)
    }

    fn larges(&self, large: f32, others: f32) -> impl Iterator<Item = usize> + use<> {
        let least = ((self.space - others) / large).floor().max(1.0);
        (least as usize..=(self.space / large).ceil() as usize).rev()
    }

    fn multi_browse(&self, size: f32) -> Arrangement {
        let large = size.min(self.space);
        let small = (large / 3.0).clamp(self.small.0, self.small.1);
        let medium = (large + small) / 2.0;
        let smalls = usize::from(self.space >= self.small.0 * 2.0);
        let larges = || self.larges(large, medium + self.small.1 * smalls as f32);
        let ideal =
            |larges, mediums, smalls| Arrangement { larges, mediums, smalls, large, medium, small };
        let best = self.best(larges().flat_map(|n| [ideal(n, 1, smalls), ideal(n, 0, smalls)]));
        if best.count() <= self.count {
            return best;
        }
        self.best(larges().map(|n| ideal(n, best.mediums, 0)))
    }

    fn hero(&self, size: Option<f32>, centered: bool) -> Arrangement {
        let large = size.map_or(self.space, |size| size.min(self.space));
        let wanted = match self.count {
            0..=1 => 0,
            _ if centered => 2,
            _ => 1,
        };
        let smalls = if self.space < self.small.0 * (wanted as f32 + 1.25) { 0 } else { wanted };
        let small = (large / 3.0).clamp(self.small.0, self.small.1);
        let ideal = |larges| Arrangement { larges, mediums: 0, smalls, large, medium: 0.0, small };
        let larges = || self.larges(large, self.small.0 * smalls as f32);
        let least = larges().min().unwrap_or(1);
        self.best(larges().filter(|&n| n == least || n + smalls <= self.count).map(ideal))
    }

    fn uncontained(&self, size: f32) -> Keylines {
        let large = size.min(self.space);
        let step = large + self.spacing;
        let larges = (self.space / step).floor().max(1.0);
        let left = self.space - larges * step;
        let limit = large * MEDIUM_TO_LARGE;
        let medium = match ANCHOR.max(left * 1.5) {
            medium if medium > limit => limit.max(left * 1.2).min(large),
            medium => medium,
        };
        let mut sizes = vec![ANCHOR.min(size).max(medium * 0.5)];
        sizes.extend(std::iter::repeat_n(large, larges as usize));
        sizes.extend((left > 0.0).then_some(medium));
        sizes.push(ANCHOR);
        Keylines::aligned(&sizes, (1, larges as usize), self.space, self.spacing, 0.0)
    }

    fn keylines(&self) -> Keylines {
        let (items, centered) = match self.kind {
            Kind::Uncontained(size) => return self.uncontained(size),
            Kind::MultiBrowse(size) => (self.multi_browse(size), false),
            Kind::Hero { size, centered } => {
                let centered = centered && self.count >= 3;
                let items = self.hero(size, centered);
                (items, centered && self.count >= items.count())
            }
        };
        let before = if centered { items.smalls / 2 } else { 0 };
        let mut sizes = vec![ANCHOR];
        sizes.extend(std::iter::repeat_n(items.small, before));
        sizes.extend(std::iter::repeat_n(items.large, items.larges));
        sizes.extend(std::iter::repeat_n(items.medium, items.mediums));
        sizes.extend(std::iter::repeat_n(items.small, items.smalls - before));
        sizes.push(ANCHOR);
        let focal = (before + 1, before + items.larges);
        let bias = if centered { 0.5 } else { 0.0 };
        Keylines::aligned(&sizes, focal, self.space, self.spacing, bias)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyline {
    pub size: f32,
    pub offset: f32,
}

impl Keyline {
    pub fn start(&self) -> f32 {
        self.offset - self.size / 2.0
    }

    pub fn end(&self) -> f32 {
        self.offset + self.size / 2.0
    }

    fn lerp(self, to: Self, t: f32) -> Self {
        Self {
            size: self.size + (to.size - self.size) * t,
            offset: self.offset + (to.offset - self.offset) * t,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keylines {
    pub lines: Vec<Keyline>,
    pub focal: (usize, usize),
    pub origin: f32,
}

impl Keylines {
    pub fn aligned(
        sizes: &[f32],
        focal: (usize, usize),
        space: f32,
        spacing: f32,
        bias: f32,
    ) -> Self {
        let size = sizes[focal.0];
        let all = (focal.1 - focal.0 + 1) as f32 * (size + spacing) - spacing;
        Self::around(sizes, focal, spacing, (space - all) * bias + size / 2.0)
    }

    fn around(sizes: &[f32], focal: (usize, usize), spacing: f32, at: f32) -> Self {
        let mut lines: Vec<_> = sizes.iter().map(|&size| Keyline { size, offset: at }).collect();
        for i in focal.0 + 1..lines.len() {
            lines[i].offset = lines[i - 1].end() + spacing + sizes[i] / 2.0;
        }
        for i in (0..focal.0).rev() {
            lines[i].offset = lines[i + 1].start() - spacing - sizes[i] / 2.0;
        }
        Self { lines, focal, origin: at - focal.0 as f32 * (sizes[focal.0] + spacing) }
    }

    fn step(&self, spacing: f32) -> f32 {
        self.lines[self.focal.0].size + spacing
    }

    fn mirrored(&self, space: f32, step: f32) -> Self {
        let last = self.lines.len() - 1;
        let turn = |line: &Keyline| Keyline { size: line.size, offset: space - line.offset };
        Self {
            lines: self.lines.iter().rev().map(turn).collect(),
            focal: (last - self.focal.1, last - self.focal.0),
            origin: space - self.origin - last as f32 * step,
        }
    }

    fn steps(&self, spacing: f32, padding: f32) -> Vec<Self> {
        let mut steps = vec![self.clone()];
        for i in 1..self.focal.0 {
            let from = &steps[i - 1];
            let neighbor = self.lines[i - 1].size;
            let end = from.lines.len() - 1;
            let mut behind = from.focal.1 + 1..end;
            let to = behind.find(|&i| from.lines[i].size == neighbor).unwrap_or(end) - 1;
            let mut sizes: Vec<_> = from.lines.iter().map(|line| line.size).collect();
            sizes[1..=to].rotate_left(1);
            let gone = from.lines[1].end() - from.lines[1].start().max(0.0) + spacing;
            let focal = (from.focal.0 - 1, from.focal.1 - 1);
            let at = from.lines[from.focal.0].offset - gone;
            steps.push(Self::around(&sizes, focal, spacing, at));
        }
        let last = &steps[steps.len() - 1];
        if padding != 0.0 || last.lines[last.focal.0].start().abs() > TOLERANCE {
            let padded = last.padded(spacing, padding);
            if steps.len() > 1 {
                steps.pop();
            }
            steps.push(padded);
        }
        steps
    }

    fn padded(&self, spacing: f32, padding: f32) -> Self {
        let less = padding / (self.lines.len() - 2) as f32;
        let sizes: Vec<_> = self.lines.iter().map(|line| (line.size - less).max(0.0)).collect();
        let first = self.lines[self.focal.0];
        let at = padding + (first.size - less) / 2.0;
        let padded = Self::around(&sizes, self.focal, spacing, at);
        Self { origin: self.origin - first.start(), ..padded }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Steps {
    pub lists: Vec<Keylines>,
    pub distance: f32,
}

impl Steps {
    fn new(lists: Vec<Keylines>, padding: f32) -> Self {
        let mut steps = Self { lists, distance: 0.0 };
        steps.distance = steps.moved(steps.lists.len() - 1).max(padding);
        steps
    }

    fn moved(&self, list: usize) -> f32 {
        (self.lists[list].origin - self.lists[0].origin).abs()
    }

    fn at(&self, way: f32) -> (&Keylines, &Keylines, f32) {
        let last = self.lists.len() - 1;
        let reached = |list| if list == last { self.distance } else { self.moved(list) };
        let to = (1..last).find(|&list| way <= reached(list)).unwrap_or(last);
        let from = to.saturating_sub(1);
        let length = reached(to) - reached(from);
        let t = if way > 0.0 && length > 0.0 { (way - reached(from)) / length } else { 0.0 };
        (&self.lists[from], &self.lists[to], t)
    }

    fn line(&self, line: usize, way: f32) -> Keyline {
        let (from, to, t) = self.at(way);
        from.lines[line].lerp(to.lines[line], t)
    }

    fn origin(&self, way: f32) -> f32 {
        let (from, to, t) = self.at(way);
        from.origin + (to.origin - from.origin) * t
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Strategy {
    pub plan: Plan,
    pub start: Steps,
    pub end: Steps,
}

impl Strategy {
    pub fn new(plan: Plan) -> Option<Self> {
        let size = match plan.kind {
            Kind::MultiBrowse(size) | Kind::Uncontained(size) => size,
            Kind::Hero { size, .. } => size.unwrap_or(plan.space),
        };
        let possible = plan.count > 0 && plan.space > 0.0 && plan.space.is_finite() && size >= 1.0;
        possible.then(|| Self::with(plan, &plan.keylines()))
    }

    pub fn with(plan: Plan, usual: &Keylines) -> Self {
        let Plan { space, spacing, padding, .. } = plan;
        let step = usual.step(spacing);
        let start = Steps::new(usual.steps(spacing, padding.0), padding.0);
        let mut end = Steps::new(usual.mirrored(space, step).steps(spacing, padding.1), padding.1);
        end.lists.iter_mut().for_each(|lines| *lines = lines.mirrored(space, step));
        Self { plan, start, end }
    }

    fn usual(&self) -> &Keylines {
        &self.start.lists[0]
    }

    pub fn item_size(&self) -> f32 {
        self.usual().lines[self.usual().focal.0].size
    }

    pub fn step(&self) -> f32 {
        self.item_size() + self.plan.spacing
    }

    pub fn max_scroll(&self) -> f32 {
        let all = self.plan.count as f32 * self.step() - self.plan.spacing;
        (all - self.plan.space).max(0.0)
    }

    fn ways(&self, scroll: f32) -> (f32, f32) {
        let max = self.max_scroll();
        let part = |from: f32, to: f32| {
            if to > from { ((scroll - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 }
        };
        let end = (max - self.end.distance).max(0.0);
        let start = if end < TOLERANCE { max } else { self.start.distance.min(max) };
        (self.start.distance * (1.0 - part(0.0, start)), self.end.distance * part(end, max))
    }

    pub fn line(&self, line: usize, scroll: f32) -> Keyline {
        let (start, end) = self.ways(scroll);
        let (start, end) = (self.start.line(line, start), self.end.line(line, end));
        let usual = self.usual().lines[line];
        Keyline {
            size: start.size + (end.size - usual.size),
            offset: start.offset + (end.offset - usual.offset),
        }
    }

    fn first_place(&self, scroll: f32) -> f32 {
        let (start, end) = self.ways(scroll);
        let origin = self.start.origin(start) + (self.end.origin(end) - self.usual().origin);
        (self.item_size() / 2.0 - scroll - origin) / self.step()
    }

    pub fn item(&self, item: usize, scroll: f32) -> Keyline {
        let last = self.usual().lines.len() - 1;
        let place = (self.first_place(scroll) + item as f32).clamp(0.0, last as f32);
        let before = (place as usize).min(last - 1);
        self.line(before, scroll).lerp(self.line(before + 1, scroll), place - before as f32)
    }

    pub fn items(&self, scroll: f32) -> Range<usize> {
        let first = -self.first_place(scroll);
        let last = first + (self.usual().lines.len() - 1) as f32;
        first.floor().max(0.0) as usize..(last.ceil() as usize + 1).min(self.plan.count)
    }

    pub fn rest(&self, item: usize) -> f32 {
        let count = self.plan.count;
        let item = item.min(count - 1);
        let at = |lines: &Keylines, focal: usize| {
            let line = lines.origin + focal as f32 * self.step();
            let center = item as f32 * self.step() + self.item_size() / 2.0;
            (center - line).clamp(0.0, self.max_scroll())
        };
        let focal = self.usual().focal;
        let is_long = count > focal.1 - focal.0 + 1;
        if is_long && let Some(list) = self.end.lists.len().checked_sub(count - item) {
            return at(&self.end.lists[list], self.end.lists[list].focal.1);
        }
        let lines = &self.start.lists[(self.start.lists.len() - 1).saturating_sub(item)];
        let place = at(lines, lines.focal.0);
        if is_long { place.min(self.rest(count - self.end.lists.len())) } else { place }
    }
}
