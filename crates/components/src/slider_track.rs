use std::ops::Range;

use material3_tokens::slider as t;
use material3_ui::{Axis, Brush, Canvas, Color, Key, Point, Radii, Rect, Size};

use crate::icon::IconSource;
use crate::ripple::fill_circle;

const INSIDE_CORNER: f32 = 2.0;
const ICON_SIZE: f32 = 20.0;
const ICON_PADDING: f32 = 10.0;
const KEY_INTERVALS: usize = 100;

#[derive(Clone, Copy)]
pub(crate) struct Scale {
    pub min: f32,
    pub max: f32,
    pub steps: usize,
}

impl Scale {
    fn intervals(&self) -> usize {
        if self.steps > 0 { self.steps + 1 } else { KEY_INTERVALS }
    }

    pub fn interval(&self) -> f32 {
        (self.max - self.min) / self.intervals() as f32
    }

    pub fn fraction(&self, value: f32) -> f32 {
        ((value - self.min) / (self.max - self.min)).max(0.0).min(1.0)
    }

    pub fn closest(&self, value: f32) -> f32 {
        if self.steps == 0 {
            return value.max(self.min).min(self.max);
        }
        let intervals = self.intervals() as f32;
        let tick = (self.fraction(value) * intervals).round();
        if tick == intervals {
            self.max
        } else {
            self.min + (self.max - self.min) * tick / intervals
        }
    }

    pub fn after_key(&self, key: Key, value: f32, direction: Direction) -> Option<f32> {
        use Direction::{Down, Left, Right, Up};
        let page = (self.intervals() / 10).clamp(1, 10) as f32;
        let intervals = match (key, direction) {
            (Key::Home, _) => return Some(self.min),
            (Key::End, _) => return Some(self.max),
            (Key::Right, Right) | (Key::Left, Left) | (Key::Down, Down) | (Key::Up, Up) => 1.0,
            (Key::Left, Right) | (Key::Right, Left) | (Key::Up, Down) | (Key::Down, Up) => -1.0,
            (Key::PageUp, Down) | (Key::PageDown, Right | Left | Up) => -page,
            (Key::PageUp | Key::PageDown, _) => page,
            _ => return None,
        };
        Some(value + intervals * self.interval())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Direction {
    #[default]
    Right,
    Left,
    Down,
    Up,
}

impl Direction {
    pub fn axis(self) -> Axis {
        match self {
            Self::Right | Self::Left => Axis::Horizontal,
            Self::Down | Self::Up => Axis::Vertical,
        }
    }

    pub fn is_reversed(self) -> bool {
        matches!(self, Self::Left | Self::Up)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Rail {
    pub direction: Direction,
    pub size: Size,
    pub thumb: f32,
    pub start: f32,
    pub length: f32,
    pub side: f32,
    pub thickness: f32,
    pub corner: f32,
}

impl Rail {
    pub fn place(&self, scale: &Scale, value: f32) -> f32 {
        let fraction = scale.fraction(value);
        if scale.steps == 0 {
            return fraction * self.length;
        }
        let last = scale.intervals() as f32;
        let tick = |i: f32| match i {
            _ if i <= 0.0 => 0.0,
            _ if i >= last => self.length,
            _ => self.corner + (self.length - 2.0 * self.corner) * i / last,
        };
        let at = fraction * last;
        let before = at.floor();
        tick(before) + (tick(before + 1.0) - tick(before)) * (at - before)
    }

    pub fn value_at(&self, scale: &Scale, position: Point) -> f32 {
        let at = (self.along(position) - self.thumb / 2.0) / self.length;
        let fraction = at.max(0.0).min(1.0);
        scale.closest(scale.min * (1.0 - fraction) + scale.max * fraction)
    }

    pub fn along(&self, position: Point) -> f32 {
        let axis = self.direction.axis();
        let at = axis.of(position);
        if self.direction.is_reversed() { axis.main(self.size) - at } else { at }
    }

    fn part(&self, from: f32, to: f32) -> Rect {
        let axis = self.direction.axis();
        let near = if self.direction.is_reversed() { axis.main(self.size) - to } else { from };
        let size = axis.size(to - from, self.thickness);
        Rect::from_origin_size(axis.point(near, self.side), size)
    }

    fn radii(&self, [low, high]: [f32; 2]) -> Radii {
        Radii(match self.direction {
            Direction::Right => [low, high, high, low],
            Direction::Left => [high, low, low, high],
            Direction::Down => [low, low, high, high],
            Direction::Up => [high, high, low, low],
        })
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Paints {
    pub active: [Color; 2],
    pub inactive: [Color; 2],
}

impl Paints {
    fn of(&self, active: bool) -> [Color; 2] {
        if active { self.active } else { self.inactive }
    }
}

#[derive(Clone)]
pub(crate) struct TrackLook {
    pub scale: Scale,
    pub paints: Paints,
    pub is_strict: bool,
    pub inside_corner: f32,
    pub gap: f32,
    pub tick_size: f32,
    pub stop_indicator: bool,
    pub icons: [[Option<IconSource>; 2]; 2],
    pub icon_size: f32,
}

impl TrackLook {
    pub fn new() -> Self {
        Self {
            scale: Scale { min: 0.0, max: 1.0, steps: 0 },
            paints: Paints::default(),
            is_strict: false,
            inside_corner: INSIDE_CORNER,
            gap: t::ACTIVE_HANDLE_LEADING_SPACE,
            tick_size: t::STOP_INDICATOR_SIZE,
            stop_indicator: true,
            icons: Default::default(),
            icon_size: ICON_SIZE,
        }
    }
}

/// The track of a slider, which the function of [`Slider::track`](crate::Slider::track) draws.
///
/// Positions are distances from the start of the track in dp, in the direction of the slider.
#[derive(Clone, Copy)]
pub struct SliderTrack<'a> {
    pub(crate) look: &'a TrackLook,
    pub(crate) rail: Rail,
    pub(crate) active: [f32; 2],
    pub(crate) low: Option<[f32; 2]>,
    pub(crate) high: [f32; 2],
}

impl SliderTrack<'_> {
    /// Returns the length in dp.
    pub fn length(&self) -> f32 {
        self.rail.length
    }

    /// Returns the thickness in dp.
    pub fn thickness(&self) -> f32 {
        self.rail.thickness
    }

    /// Returns the positions between which the track is active, up to the middle of the thumb.
    pub fn active(&self) -> Range<f32> {
        self.active[0]..self.active[1]
    }

    /// Returns the visible parts of the track, and whether each of them is active.
    ///
    /// They leave out the gaps around the thumbs. Empty parts are missing.
    #[doc(alias = "thumbTrackGapSize")]
    pub fn parts(&self) -> impl Iterator<Item = (Range<f32>, bool)> {
        let before = self.low.map(|[end, _]| (0.0..end, false));
        let start = self.low.map_or(0.0, |[_, start]| start);
        let after = (self.high[1]..self.rail.length, false);
        let parts = before.into_iter().chain([(start..self.high[0], true), after]);
        parts.filter(|(part, _)| part.end > part.start)
    }

    /// Returns the positions of the ticks, including both ends. Without steps there are none.
    #[doc(alias = "tickFractions")]
    pub fn ticks(&self) -> impl DoubleEndedIterator<Item = f32> + ExactSizeIterator {
        let Rail { corner, length, .. } = self.rail;
        let steps = self.look.scale.steps;
        let count = if steps > 0 { steps + 2 } else { 0 };
        let tick = move |i| corner + (length - 2.0 * corner) * i as f32 / (steps + 1) as f32;
        (0..count).map(tick)
    }

    /// Returns the area on the canvas that a part of the track covers.
    pub fn rect(&self, part: Range<f32>) -> Rect {
        self.rail.part(self.rail.start + part.start, self.rail.start + part.end)
    }

    /// Returns the color of the active or the inactive part.
    pub fn color(&self, active: bool) -> Color {
        self.look.paints.of(active)[0]
    }

    /// Returns the color of ticks on the active or the inactive part.
    pub fn tick_color(&self, active: bool) -> Color {
        self.look.paints.of(active)[1]
    }

    /// Draws the usual track, for example below something of your own.
    pub fn draw(&self, c: &mut Canvas<'_>) {
        let Self { low, high, .. } = *self;
        let Rail { corner: outside, length, .. } = self.rail;
        let inside = self.look.inside_corner;
        match low {
            None => self.part(c, 0.0..high[0], [outside, inside], true, None),
            Some(low) => {
                self.part(c, 0.0..low[0], [outside, inside], false, Some(outside));
                self.part(c, low[1]..high[0], [inside, inside], true, None);
            }
        }
        self.part(c, high[1]..length, [inside, outside], false, Some(length - outside));
    }

    fn part(
        &self,
        c: &mut Canvas<'_>,
        part: Range<f32>,
        corners: [f32; 2],
        active: bool,
        end: Option<f32>,
    ) {
        let (look, rail) = (self.look, &self.rail);
        let Range { start: from, end: to } = part;
        if to - from <= if look.is_strict { corners[0].max(corners[1]) } else { 0.0 } {
            return;
        }
        let [track, top] = look.paints.of(active);
        c.fill_rrect(self.rect(from..to), rail.radii(corners), &Brush::Solid(track));

        let icons = &look.icons[active as usize];
        let count = icons.iter().flatten().count() as f32;
        let has_space = to - from >= count * look.icon_size + 2.0 * ICON_PADDING;
        let inset = ICON_PADDING + look.icon_size / 2.0;
        let icons = icons.iter().zip([from + inset, to - inset]);
        let icons = icons.filter_map(|(icon, at)| Some((icon.as_ref()?, at)));
        let icons = icons.filter(|_| has_space);

        let mut dot = |at: f32, size: f32, color: Color| {
            let is_covered =
                |(_, icon): (&IconSource, f32)| (icon - at).abs() < (look.icon_size + size) / 2.0;
            let is_inside = at - size / 4.0 > from && at + size / 4.0 < to;
            if is_inside && !icons.clone().any(is_covered) {
                fill_circle(c, self.rect(at..at).center(), size / 2.0, &Brush::Solid(color));
            }
        };
        if look.tick_size > 0.0 {
            let ends = look.stop_indicator as usize;
            let ticks = self.ticks().rev().skip(ends).rev();
            for at in ticks.skip(ends * self.low.is_some() as usize) {
                dot(at, look.tick_size, top);
            }
        }
        if let Some(end) = end.filter(|_| look.stop_indicator) {
            dot(end, t::STOP_INDICATOR_SIZE, look.paints.active[0]);
        }

        for (icon, at) in icons {
            let center = self.rect(at..at).center();
            let bounds = Rect::from_center_size(center, Size::square(look.icon_size));
            c.within(bounds, |c| icon.draw(c, top));
        }
    }
}
