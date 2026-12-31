use std::cell::Cell;
use std::rc::Rc;

use material3_ui::{
    Axis, Canvas, Color, Easing, Insets, LazyState, Modifier, Point, PointerButton, PointerEvent,
    PointerKind, Radii, Rect, ScrollState, Size, Stack, State, Ui,
};

use crate::color::ColorScheme;
use crate::setters::setters;
use crate::theme::Material;

const THICKNESS: f32 = 4.0;
const INTERACTIVE_THICKNESS: f32 = 8.0;
const INSET: [f32; 2] = [2.0, 0.0];
const INTERACTIVE_INSET: [f32; 2] = [2.0, 2.0];
const MIN_LENGTH: f32 = 24.0;
const MAX_LENGTH: f32 = 0.9;
const FADE_DELAY: f64 = 0.4;
const FADE_DURATION: f64 = 0.25;

const OPACITY: f32 = 0.7;
const HOVERED_OPACITY: f32 = 0.8;
const PRESSED_OPACITY: f32 = 0.95;

/// The state of scrollable content that a [`Scrollbar`] shows and changes.
///
/// [`ScrollState`] and [`LazyState`] implement it.
pub trait ScrollPosition {
    /// Returns how far the content is scrolled, in dp.
    fn position(&self) -> f32;

    /// Returns the length of the whole content in dp.
    fn length(&self) -> f32;

    /// Returns the length of the visible part in dp.
    fn viewport(&self) -> f32;

    /// Scrolls the content to a position in dp.
    fn scroll_to(&self, position: f32);
}

impl ScrollPosition for ScrollState {
    fn position(&self) -> f32 {
        self.offset()
    }

    fn length(&self) -> f32 {
        self.max() + self.viewport()
    }

    fn viewport(&self) -> f32 {
        ScrollState::viewport(*self)
    }

    fn scroll_to(&self, position: f32) {
        ScrollState::scroll_to(*self, position);
    }
}

impl ScrollPosition for LazyState {
    fn position(&self) -> f32 {
        self.extent().0
    }

    fn length(&self) -> f32 {
        self.extent().1
    }

    fn viewport(&self) -> f32 {
        LazyState::viewport(*self)
    }

    fn scroll_to(&self, position: f32) {
        self.scroll_to_position(position);
    }
}

/// The colors of a [`Scrollbar`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarColors {
    /// The color of the thumb.
    pub thumb: Color,
    /// The color of the thumb while the mouse is over it.
    pub hovered_thumb: Color,
    /// The color of the thumb while it is pressed.
    pub pressed_thumb: Color,
    /// The color of the thumb while it is dragged.
    pub dragged_thumb: Color,
    /// The color of the track behind the thumb.
    pub track: Color,
}

impl ScrollbarColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        Self {
            thumb: c.outline.with_alpha(OPACITY),
            hovered_thumb: c.outline.with_alpha(HOVERED_OPACITY),
            pressed_thumb: c.outline.with_alpha(PRESSED_OPACITY),
            dragged_thumb: c.outline.with_alpha(PRESSED_OPACITY),
            track: Color::TRANSPARENT,
        }
    }
}

/// A bar on top of scrollable content that shows which part is visible.
///
/// It appears during scrolling and fades out afterwards.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let scroll = ui.scroll_state();
/// Scrollbar::vertical(scroll).interactive().show(ui, |ui| {
///     let page = Column::new().modifier(Modifier::new().fill().vertical_scroll(scroll));
///     page.show(ui, |ui| {
///         for line in 1..=100 {
///             ui.key(line, |ui| ui.text(format!("Line {line}")));
///         }
///     });
/// });
/// # }
/// ```
#[must_use = "call `show` to add the content"]
#[doc(alias = "nonInteractiveScrollbar", alias = "interactiveScrollbar")]
pub struct Scrollbar {
    content: Rc<dyn ScrollPosition>,
    axis: Axis,
    modifier: Modifier,
    interactive: bool,
    reversed: bool,
    fading: bool,
    thickness: Option<f32>,
    inset: Option<[f32; 2]>,
    colors: Option<ScrollbarColors>,
}

impl Scrollbar {
    /// Creates a bar at the end side of content that scrolls vertically.
    ///
    /// `content` is the state of the content.
    pub fn vertical(content: impl ScrollPosition + 'static) -> Self {
        Self::new(Axis::Vertical, content)
    }

    /// Creates a bar at the bottom of content that scrolls horizontally.
    ///
    /// `content` is the state of the content.
    pub fn horizontal(content: impl ScrollPosition + 'static) -> Self {
        Self::new(Axis::Horizontal, content)
    }

    fn new(axis: Axis, content: impl ScrollPosition + 'static) -> Self {
        Self {
            content: Rc::new(content),
            axis,
            modifier: Modifier::new(),
            interactive: false,
            reversed: false,
            fading: true,
            thickness: None,
            inset: None,
            colors: None,
        }
    }

    setters!(modifier);

    /// Lets users drag the thumb and click on the track. The bar is then thicker.
    pub fn interactive(mut self) -> Self {
        self.interactive = true;
        self
    }

    /// Turns the direction around, for content that starts at the other end.
    pub fn reversed(mut self) -> Self {
        self.reversed = true;
        self
    }

    /// Keeps the bar visible as long as there is something to scroll.
    pub fn always_visible(mut self) -> Self {
        self.fading = false;
        self
    }

    /// Sets the thickness in dp. The default is 4, and 8 for interactive bars.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    /// Sets the space at the two ends of the bar and the space to the edge of the content, in dp.
    ///
    /// The default is 2 and 0, and 2 and 2 for interactive bars. The safe area of the window is
    /// added.
    pub fn inset(mut self, ends: f32, edge: f32) -> Self {
        self.inset = Some([ends, edge]);
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: ScrollbarColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds `content` with the bar on top. `content` has to do the scrolling itself.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let (rtl, safe) = (ui.is_rtl(), ui.safe_area());
        let (thickness, inset) = if self.interactive {
            (INTERACTIVE_THICKNESS, INTERACTIVE_INSET)
        } else {
            (THICKNESS, INSET)
        };
        let [ends, edge] = self.inset.unwrap_or(inset);
        let bar = Rc::new(Bar {
            content: self.content,
            axis: self.axis,
            rtl,
            flipped: self.reversed ^ (rtl && self.axis == Axis::Horizontal),
            thickness: self.thickness.unwrap_or(thickness),
            insets: match self.axis {
                Axis::Vertical => {
                    Insets::new(0.0, safe.top + ends, safe.end + edge, safe.bottom + ends)
                }
                Axis::Horizontal => {
                    Insets::new(safe.start + ends, 0.0, safe.end + ends, safe.bottom + edge)
                }
            },
            colors: self.colors.unwrap_or_else(|| ScrollbarColors::new(&ui.theme().colors)),
            fading: self.fading,
            grip: ui.remember(|| None),
            mouse: ui.remember(|| None),
            shown: ui.memo((), |_| Shown::default()),
        });

        let drawn = bar.clone();
        let mut modifier = self.modifier.draw_front(move |c| drawn.draw(c));
        if self.interactive {
            let hovered = bar.clone();
            modifier = modifier
                .on_hover(move |mouse| hovered.hover(mouse))
                .on_pointer(move |event| bar.touch(event));
        }
        Stack::new().modifier(modifier).stretch().show(ui, content);
    }
}

struct Bar {
    content: Rc<dyn ScrollPosition>,
    axis: Axis,
    rtl: bool,
    flipped: bool,
    thickness: f32,
    insets: Insets,
    colors: ScrollbarColors,
    fading: bool,
    grip: State<Option<Grip>>,
    mouse: State<Option<Point>>,
    shown: Rc<Shown>,
}

#[derive(Clone, Copy, PartialEq)]
struct Grip {
    at: f32,
    beside: bool,
    moved: bool,
}

#[derive(Default)]
struct Shown {
    size: Cell<Size>,
    position: Cell<Option<f32>>,
    in_use: Cell<bool>,
    opacity: Cell<f32>,
    since: Cell<f64>,
}

struct Thumb {
    start: f32,
    length: f32,
    travel: f32,
    range: f32,
}

impl Bar {
    fn track(&self, size: Size) -> Rect {
        let i = self.insets;
        let (left, right) = if self.rtl { (i.end, i.start) } else { (i.start, i.end) };
        let inner = Rect::new(left, i.top, size.width - right, size.height - i.bottom);
        match self.axis {
            Axis::Vertical if self.rtl => Rect { x1: inner.x0 + self.thickness, ..inner },
            Axis::Vertical => Rect { x0: inner.x1 - self.thickness, ..inner },
            Axis::Horizontal => Rect { y0: inner.y1 - self.thickness, ..inner },
        }
    }

    fn thumb(&self, track: Rect) -> Option<Thumb> {
        let (content, viewport) = (self.content.length(), self.content.viewport());
        let (space, range) = (self.axis.main(track.size()), content - viewport);
        if range <= 0.0 || viewport <= 0.0 || space < MIN_LENGTH {
            return None;
        }
        let length = (space * viewport / content).min(space * MAX_LENGTH).max(MIN_LENGTH);
        let travel = space - length;
        let start = (self.content.position() / range).clamp(0.0, 1.0) * travel;
        Some(Thumb { start, length, travel, range })
    }

    fn along(&self, track: Rect, point: Point) -> f32 {
        let at = self.axis.of(point - track.origin());
        if self.flipped { self.axis.main(track.size()) - at } else { at }
    }

    fn draw(&self, c: &mut Canvas<'_>) {
        self.shown.size.set(c.size());
        let track = self.track(c.size());
        let Some(thumb) = self.thumb(track) else { return self.shown.opacity.set(0.0) };
        let (grip, mouse) = (self.grip.get(), self.mouse.get());
        let opacity = self.opacity(c, grip.is_some() || mouse.is_some());
        self.shown.opacity.set(opacity);

        let hovered = mouse.is_some_and(|mouse| thumb.covers(self.along(track, mouse)));
        let color = match grip {
            Some(grip) if grip.moved => self.colors.dragged_thumb,
            Some(grip) if !grip.beside => self.colors.pressed_thumb,
            _ if hovered => self.colors.hovered_thumb,
            _ => self.colors.thumb,
        };
        let start = if self.flipped { thumb.travel - thumb.start } else { thumb.start };
        let at = track.origin() + self.axis.point(start, 0.0);
        let size = self.axis.size(thumb.length, self.thickness);
        c.fill_rect(track, &self.colors.track.fade(opacity).into());
        c.fill_rrect(Rect::from_origin_size(at, size), Radii::FULL, &color.fade(opacity).into());
    }

    fn opacity(&self, c: &mut Canvas<'_>, in_use: bool) -> f32 {
        if !self.fading {
            return 1.0;
        }
        let (now, shown) = (c.now(), &self.shown);
        let position = self.content.position();
        let moved = shown.position.replace(Some(position)).is_some_and(|last| last != position);
        if shown.in_use.replace(in_use) || in_use || moved {
            shown.since.set(now);
        } else if shown.opacity.get() == 0.0 {
            return 0.0;
        }
        if in_use {
            return 1.0;
        }
        let end = shown.since.get() + FADE_DELAY;
        if now < end {
            c.redraw_at(end);
            return 1.0;
        }
        let faded = ((now - end) / c.duration(FADE_DURATION)) as f32;
        if faded >= 1.0 {
            return 0.0;
        }
        c.time();
        1.0 - Easing::FAST_OUT_SLOW_IN.apply(faded)
    }

    fn covers(&self, size: Size, point: Point) -> bool {
        self.track(size).expand(INTERACTIVE_INSET[1]).contains(point)
    }

    fn hover(&self, mouse: Option<Point>) {
        self.mouse.set(mouse.filter(|&mouse| self.covers(self.shown.size.get(), mouse)));
    }

    fn touch(&self, event: &PointerEvent) -> bool {
        let track = self.track(event.size);
        let (thumb, at) = (self.thumb(track), self.along(track, event.position));
        let grip = match (event.kind, self.grip.peek(), &thumb) {
            (PointerKind::Up | PointerKind::Cancel, ..) => None,
            (PointerKind::Move, Some(grip), _) => Some(Grip { moved: true, ..grip }),
            (PointerKind::Down, None, Some(thumb)) => {
                let visible = self.shown.opacity.get() > 0.0 || self.mouse.peek().is_some();
                let primary = event.button == PointerButton::Primary;
                if !visible || !primary || !self.covers(event.size, event.position) {
                    return false;
                }
                let beside = !thumb.covers(at);
                let start = if beside {
                    (at - thumb.length / 2.0).min(thumb.travel).max(0.0)
                } else {
                    thumb.start
                };
                Some(Grip { at: at - start, beside, moved: false })
            }
            _ => return false,
        };
        self.grip.set(grip);
        if let (Some(grip), Some(thumb)) = (grip, thumb)
            && (grip.moved || grip.beside)
            && thumb.travel > 0.0
        {
            let start = (at - grip.at).min(thumb.travel).max(0.0);
            self.content.scroll_to(start / thumb.travel * thumb.range);
        }
        true
    }
}

impl Thumb {
    fn covers(&self, at: f32) -> bool {
        (self.start..=self.start + self.length).contains(&at)
    }
}
