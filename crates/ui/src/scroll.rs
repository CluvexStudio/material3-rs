use std::rc::Rc;

use material3_render::Point;

use crate::layout::Axis;
use crate::motion::{Anim, Motion, SLOWING, momentum, slowing_time};
use crate::preferences::Preferences;
use crate::state::State;
use crate::tree::NodeId;

const STRETCH: f32 = 1.4;
const LANDING_TIME: f32 = 0.25;
const LANDING: Motion = Motion::spring(1.0, 400.0);
pub(crate) const REVEAL: Motion = Motion::spring(1.0, 700.0);
const WHEEL_SPEED: f32 = 1000.0;
const SLOW: f32 = 400.0;

const RETURN: Motion = Motion::spring(0.98, 608.0);
const IMPACT: f32 = 13.0;
const RELAXING: f32 = 4.0;
const RELAXED: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollState {
    offset: Anim<f32>,
    max: State<f32>,
    viewport: State<f32>,
}

impl ScrollState {
    pub fn new(offset: f32) -> Self {
        Self {
            offset: Anim::new(offset),
            max: State::new(f32::INFINITY),
            viewport: State::new(0.0),
        }
    }

    pub(crate) fn dispose(self) {
        self.offset.dispose();
        self.max.dispose();
        self.viewport.dispose();
    }

    pub fn offset(self) -> f32 {
        self.offset.get()
    }

    pub fn peek(self) -> f32 {
        self.offset.peek()
    }

    pub fn max(self) -> f32 {
        let max = self.max.get();
        if max.is_finite() { max } else { 0.0 }
    }

    pub fn viewport(self) -> f32 {
        self.viewport.get()
    }

    pub fn is_scrolling(self) -> bool {
        self.offset.is_running()
    }

    pub fn scroll_by(self, delta: f32) -> f32 {
        let from = self.offset.peek();
        let to = (from + delta).clamp(0.0, self.max.peek());
        if to != from {
            self.offset.snap_to(to);
        }
        to - from
    }

    pub fn scroll_to(self, offset: f32) {
        self.offset.snap_to(offset.clamp(0.0, self.max.peek()));
    }

    pub fn animate_to(self, offset: f32, motion: Motion) {
        self.offset.animate_to(offset.clamp(0.0, self.max.peek()), motion);
    }

    pub fn stop(self) {
        self.offset.stop();
    }

    pub(crate) fn report(self, viewport: f32, content: f32) {
        let max = (content - viewport).max(0.0);
        self.viewport.set(viewport);
        self.max.set(max);
        if self.offset.peek() > max {
            self.offset.snap_to(max);
        }
    }

    pub(crate) fn shift(self, axis: Axis, reverse: bool, rtl: bool) -> Point {
        let offset = self.offset.peek();
        let from_end = reverse ^ (axis == Axis::Horizontal && rtl);
        let max = self.max.peek();
        let shift = if from_end && max.is_finite() { offset - max } else { -offset };
        axis.point(shift, 0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollSource {
    User,
    Wheel,
    Fling,
}

pub trait Scrollable {
    fn scroll_by(&self, delta: f32) -> f32;

    fn glide_by(&self, distance: f32) {
        self.scroll_by(distance);
    }

    fn stop(&self) {}

    fn notch(&self, distance: f32) -> bool {
        let _ = distance;
        false
    }

    fn position(&self) -> Option<(f32, f32)> {
        None
    }

    fn settle(&self, distance: f32, velocity: f32) -> Option<f32> {
        let _ = (distance, velocity);
        None
    }
}

pub fn resting_place(
    count: usize,
    step: f32,
    max_fling: f32,
    distance: f32,
    velocity: f32,
    place: impl Fn(usize) -> f32,
) -> usize {
    let way = (distance.abs() - step).min((max_fling - 1.0) * step).max(0.0).copysign(distance);
    let first_from = |limit: f32| {
        let (mut first, mut end) = (0, count);
        while first < end {
            let middle = usize::midpoint(first, end);
            if place(middle) < limit { first = middle + 1 } else { end = middle }
        }
        first
    };
    let last = count.saturating_sub(1);
    if velocity > SLOW {
        first_from(way + 0.5).min(last)
    } else if velocity < -SLOW {
        first_from(way - 0.5).saturating_sub(1)
    } else {
        let next = first_from(way).min(last);
        let previous = next.saturating_sub(1);
        if place(next) - way < way - place(previous) { next } else { previous }
    }
}

impl Scrollable for ScrollState {
    fn scroll_by(&self, delta: f32) -> f32 {
        ScrollState::scroll_by(*self, delta)
    }

    fn glide_by(&self, distance: f32) {
        self.animate_to(self.peek() + distance, REVEAL);
    }

    fn stop(&self) {
        ScrollState::stop(*self);
    }

    fn position(&self) -> Option<(f32, f32)> {
        let max = self.max.peek();
        max.is_finite().then(|| (self.peek(), max))
    }
}

pub struct Scroller {
    pub(crate) target: Rc<dyn Scrollable>,
    pub(crate) axis: Axis,
    pub(crate) enabled: bool,
    pub(crate) reverse: bool,
    overscroll: bool,
}

impl Scroller {
    pub fn new(target: impl Scrollable + 'static, axis: Axis) -> Self {
        Self { target: Rc::new(target), axis, enabled: true, reverse: false, overscroll: true }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn reversed(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    #[doc(alias = "OverscrollEffect")]
    pub fn overscroll(mut self, overscroll: bool) -> Self {
        self.overscroll = overscroll;
        self
    }

    fn is_at_end(&self, delta: f32) -> bool {
        let Some((at, max)) = self.target.position().filter(|_| self.overscroll) else {
            return false;
        };
        let end = if delta * self.forward() > 0.0 { at >= max - 0.5 } else { at <= 0.5 };
        max > 0.5 && end
    }

    pub(crate) fn sign(&self, rtl: bool) -> f32 {
        if rtl && self.axis == Axis::Horizontal { 1.0 } else { -1.0 }
    }

    pub(crate) fn forward(&self) -> f32 {
        if self.reverse { -1.0 } else { 1.0 }
    }

    fn scroll_by(&self, delta: f32) -> f32 {
        self.forward() * self.target.scroll_by(self.forward() * delta)
    }

    pub(crate) fn notch(&self, distance: f32) -> bool {
        self.target.notch(self.forward() * distance)
    }

    fn settle(&self, distance: f32, velocity: f32) -> Option<f32> {
        let sign = self.forward();
        Some(sign * self.target.settle(sign * distance, sign * velocity)?)
    }
}

#[doc(alias = "NestedScrollConnection")]
pub trait NestedScroll {
    fn pre_scroll(&self, axis: Axis, delta: f32, source: ScrollSource) -> f32 {
        let _ = (axis, delta, source);
        0.0
    }

    fn post_scroll(&self, axis: Axis, consumed: f32, left: f32, source: ScrollSource) -> f32 {
        let _ = (axis, consumed, left, source);
        0.0
    }

    fn pre_fling(&self, axis: Axis, velocity: f32) -> f32 {
        let _ = (axis, velocity);
        0.0
    }

    fn post_fling(&self, axis: Axis, left: f32) -> f32 {
        let _ = (axis, left);
        0.0
    }
}

struct Stretch {
    node: NodeId,
    axis: Axis,
    by: Anim<f32>,
    side: f32,
    extent: f32,
    held: bool,
}

impl Stretch {
    fn recede(&mut self, velocity: f32) {
        self.held = false;
        self.by.fling_to(0.0, velocity, RETURN);
    }
}

impl Drop for Stretch {
    fn drop(&mut self) {
        self.by.dispose();
    }
}

#[derive(Default)]
pub(crate) struct Stretches {
    all: Vec<Stretch>,
    pub is_new: bool,
}

impl Stretches {
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> {
        self.all.iter().map(|stretch| stretch.node)
    }

    fn find(&mut self, chain: &Chain) -> Option<&mut Stretch> {
        let axis = chain.scroller.axis;
        self.all.iter_mut().find(|s| s.node == chain.node && s.axis == axis)
    }

    fn at_end(&mut self, chain: &Chain, delta: f32) -> &mut Stretch {
        let (node, axis, extent) = (chain.node, chain.scroller.axis, chain.extent);
        let at = self.all.iter().position(|s| s.node == node && s.axis == axis);
        let at = at.unwrap_or_else(|| {
            let by = Anim::scrolling(0.0);
            self.all.push(Stretch { node, axis, by, side: 0.0, extent, held: false });
            self.is_new = true;
            self.all.len() - 1
        });
        let stretch = &mut self.all[at];
        stretch.extent = extent;
        let side = delta.signum();
        if stretch.side != side {
            stretch.by.snap_to(0.0);
            stretch.side = side;
        }
        stretch
    }

    fn relax(&mut self, chain: &Chain, delta: f32, source: ScrollSource) -> f32 {
        let Some(stretch) = self.find(chain) else { return 0.0 };
        let by = stretch.by.peek();
        if source == ScrollSource::User && !stretch.held {
            stretch.held = true;
            stretch.by.stop();
        }
        if by * delta >= 0.0 {
            return 0.0;
        }
        let factor = if source == ScrollSource::Fling { RELAXING } else { 1.0 };
        let left = by + delta * factor;
        let is_relaxed = left * by <= 0.0;
        stretch.by.snap_to(if is_relaxed { 0.0 } else { left });
        if !stretch.held {
            stretch.recede(0.0);
        }
        if is_relaxed { -by / factor } else { delta }
    }

    fn pull(&mut self, chain: &Chain, delta: f32) {
        if !chain.scroller.is_at_end(delta) || !Preferences::current().is_animated() {
            return;
        }
        let stretch = self.at_end(chain, delta);
        stretch.held = true;
        let by = stretch.by.peek() + delta;
        stretch.by.snap_to(by.min(stretch.extent).max(-stretch.extent));
    }

    fn let_go(&mut self, chain: &Chain, velocity: f32) -> f32 {
        let Some(stretch) = self.find(chain) else { return velocity };
        let by = stretch.by.peek();
        let is_weak = by * velocity < 0.0 && momentum(velocity).abs() <= by.abs();
        stretch.recede(if is_weak { velocity * IMPACT } else { 0.0 });
        if is_weak { 0.0 } else { velocity }
    }

    fn absorb(&mut self, chain: &Chain, velocity: f32) {
        let is_moving = velocity.abs() > 1.0 && chain.scroller.is_at_end(velocity);
        if is_moving && Preferences::current().is_animated() {
            self.at_end(chain, velocity).recede(velocity * IMPACT);
        }
    }

    pub fn advance(&mut self) {
        let before = self.all.len();
        self.all.retain_mut(|stretch| {
            let by = stretch.by.peek() * stretch.side;
            if by > stretch.extent {
                stretch.by.snap_to(stretch.extent * stretch.side);
                stretch.recede(0.0);
            }
            stretch.held || by >= RELAXED || stretch.by.velocity() * stretch.side > 0.0
        });
        self.is_new |= self.all.len() != before;
    }

    pub fn retain(&mut self, is_there: impl Fn(NodeId, Axis) -> bool) {
        self.all.retain(|stretch| is_there(stretch.node, stretch.axis));
    }

    pub fn of(&self, node: NodeId, axis: Axis) -> Option<f32> {
        const STRENGTH: f32 = 0.016;
        const STEEP: f32 = 0.33;
        let stretch = self.all.iter().find(|s| s.node == node && s.axis == axis)?;
        let part = (stretch.by.get() * stretch.side / stretch.extent.max(1.0)).clamp(0.0, 1.0);
        let steep = 1.0 - (-part * std::f32::consts::E / STEEP).exp();
        (part > 0.0).then_some(stretch.side * STRENGTH * (part + steep))
    }
}

#[derive(Clone)]
pub(crate) enum Link {
    Connection(Rc<dyn NestedScroll>),
    Outer(NodeId, Rc<Scroller>, f32),
}

pub(crate) struct Chain {
    pub node: NodeId,
    pub scroller: Rc<Scroller>,
    pub extent: f32,
    pub links: Vec<Link>,
}

impl Chain {
    pub fn scroll(&self, delta: f32, source: ScrollSource, stretches: &mut Stretches) -> f32 {
        let relaxed = stretches.relax(self, delta, source);
        let used = self.pass_on(delta - relaxed, source);
        let left = delta - relaxed - used;
        if source == ScrollSource::User && left.abs() > 0.1 {
            stretches.pull(self, left);
        }
        relaxed + used
    }

    fn pass_on(&self, delta: f32, source: ScrollSource) -> f32 {
        let axis = self.scroller.axis;
        let mut left = delta;
        for link in self.links.iter().rev() {
            if let Link::Connection(connection) = link {
                left -= connection.pre_scroll(axis, left, source);
            }
        }
        let offered = left;
        if left != 0.0 {
            left -= self.scroller.scroll_by(left);
        }
        for link in &self.links {
            left -= match link {
                Link::Connection(connection) => {
                    connection.post_scroll(axis, offered - left, left, source)
                }
                Link::Outer(_, outer, _) if left != 0.0 => outer.scroll_by(left),
                Link::Outer(..) => 0.0,
            };
        }
        delta - left
    }

    pub fn release(self: &Rc<Self>, velocity: f32, stretches: &mut Stretches) -> Vec<Glide> {
        let velocity = stretches.let_go(self, velocity);
        let mut velocity = self.pre_fling(velocity);
        let mut glides = Vec::new();
        for (i, link) in self.links.iter().enumerate() {
            let Link::Outer(node, outer, extent) = link else { continue };
            if outer.settle(0.0, 0.0).is_some_and(|rest| rest.abs() > 0.5) {
                let (links, extent) = (self.links[i + 1..].to_vec(), *extent);
                let chain = Rc::new(Self { node: *node, scroller: outer.clone(), extent, links });
                let rest = outer.settle(momentum(velocity), velocity);
                glides.extend(chain.glide(velocity, rest, stretches));
                velocity = 0.0;
                break;
            }
        }
        let rest = self.scroller.settle(momentum(velocity), velocity);
        glides.extend(self.glide(velocity, rest, stretches));
        glides
    }

    fn stop(self: &Rc<Self>, distance: f32, stretches: &mut Stretches) -> Option<Glide> {
        self.pre_fling(0.0);
        let rest = self.scroller.settle(0.0, WHEEL_SPEED.copysign(distance));
        self.glide(0.0, rest, stretches)
    }

    fn pre_fling(&self, velocity: f32) -> f32 {
        self.links.iter().rev().fold(velocity, |left, link| match link {
            Link::Connection(connection) => left - connection.pre_fling(self.scroller.axis, left),
            Link::Outer(..) => left,
        })
    }

    fn glide(
        self: &Rc<Self>,
        velocity: f32,
        rest: Option<f32>,
        stretches: &mut Stretches,
    ) -> Option<Glide> {
        if rest.map_or(velocity.abs() < 50.0, |rest| rest.abs() < 0.01) {
            let left = self.end(velocity);
            if rest.is_none() {
                stretches.absorb(self, left);
            }
            return None;
        }
        let position = Anim::scrolling(0.0);
        match rest {
            None => position.decay(velocity),
            Some(rest) if (0.0..STRETCH).contains(&(rest / momentum(velocity))) => {
                let time = slowing_time(velocity, rest).max(LANDING_TIME);
                position.animate_to(rest, Motion::tween(time, SLOWING));
            }
            Some(rest) => position.fling_to(rest, velocity, LANDING),
        }
        let source = ScrollSource::Fling;
        Some(Glide { chain: self.clone(), position, travelled: 0.0, source, last: false })
    }

    fn end(&self, velocity: f32) -> f32 {
        self.links.iter().fold(velocity, |left, link| match link {
            Link::Connection(connection) => left - connection.post_fling(self.scroller.axis, left),
            Link::Outer(..) => left,
        })
    }
}

pub(crate) struct Glide {
    pub chain: Rc<Chain>,
    position: Anim<f32>,
    travelled: f32,
    pub source: ScrollSource,
    last: bool,
}

impl Glide {
    pub fn wheel(chain: Rc<Chain>) -> Self {
        let position = Anim::new(0.0);
        Self { chain, position, travelled: 0.0, source: ScrollSource::Wheel, last: false }
    }

    pub fn push(&self, delta: f32) {
        self.position.animate_to(self.position.target() + delta, Motion::spring(1.0, 700.0));
    }

    pub fn advance(&mut self, stretches: &mut Stretches) -> bool {
        let position = self.position.peek();
        let delta = position - self.travelled;
        self.travelled = position;
        let used =
            if delta == 0.0 { 0.0 } else { self.chain.scroll(delta, self.source, stretches) };
        let running = self.position.is_running();
        if running && (delta == 0.0 || used != 0.0) {
            return true;
        }
        let Some(next) = self.next(stretches) else { return false };
        *self = next;
        true
    }

    fn next(&self, stretches: &mut Stretches) -> Option<Self> {
        if self.source == ScrollSource::Wheel {
            return self.chain.stop(self.travelled, stretches);
        }
        let rest = self.chain.scroller.settle(0.0, 0.0).filter(|_| !self.last);
        match rest {
            Some(rest) if rest.abs() > 0.5 => {
                let mut next = self.chain.glide(0.0, Some(rest), stretches)?;
                next.last = true;
                return Some(next);
            }
            Some(rest) if rest != 0.0 => _ = self.chain.scroll(rest, self.source, stretches),
            _ => {}
        }
        let left = self.chain.end(self.position.velocity());
        stretches.absorb(&self.chain, left);
        None
    }

    pub fn is_fast(&self) -> bool {
        self.position.velocity().abs() > 100.0
    }
}

impl Drop for Glide {
    fn drop(&mut self) {
        self.position.dispose();
    }
}
