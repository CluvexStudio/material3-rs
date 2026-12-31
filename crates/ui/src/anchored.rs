use crate::input::Drag;
use crate::layout::Axis;
use crate::motion::{Anim, Motion};
use crate::state::State;

struct Data<T> {
    anchors: Vec<(T, f32)>,
    target: T,
    settled: T,
    motion: Motion,
    dragged: bool,
    threshold: fn(f32) -> f32,
    fling: f32,
}

impl<T: Copy + PartialEq> Data<T> {
    fn offset_of(&self, value: T) -> Option<f32> {
        self.anchors.iter().find(|a| a.0 == value).map(|a| a.1)
    }

    fn closest(&self, offset: f32) -> Option<(T, f32)> {
        let distance = |a: &(T, f32)| (a.1 - offset).abs();
        self.anchors.iter().copied().min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    fn next(&self, offset: f32, forward: bool) -> Option<(T, f32)> {
        let is_ahead = |a: &&(T, f32)| if forward { a.1 >= offset } else { a.1 <= offset };
        let distance = |a: &(T, f32)| (a.1 - offset).abs();
        let ahead = self.anchors.iter().filter(is_ahead).copied();
        ahead.min_by(|a, b| distance(a).total_cmp(&distance(b))).or_else(|| self.closest(offset))
    }

    fn after_drag(&self, offset: f32, velocity: f32) -> Option<(T, f32)> {
        if velocity == 0.0 {
            return self.closest(offset);
        }
        let forward = velocity > 0.0;
        let (ahead, behind) = (self.next(offset, forward)?, self.next(offset, !forward)?);
        let far_enough = (offset - behind.1).abs() >= (self.threshold)((ahead.1 - behind.1).abs());
        Some(if velocity.abs() >= self.fling || far_enough { ahead } else { behind })
    }
}

/// The position of something that is dragged between fixed places, such as a sheet or a switch.
///
/// Each place has a value of the type `T` and an offset in dp.
#[doc(alias = "AnchoredDraggableState")]
pub struct Anchored<T: 'static> {
    offset: Anim<f32>,
    data: State<Data<T>>,
}

impl<T> Clone for Anchored<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Anchored<T> {}

impl<T> PartialEq for Anchored<T> {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}

impl<T: Copy + PartialEq + 'static> Anchored<T> {
    /// Creates a position that lives as long as the thread and starts at `initial`.
    ///
    /// Inside the interface, use [`Ui::anchored`](crate::Ui::anchored) instead. The offset is `0.0`
    /// until [`set_anchors`](Self::set_anchors) is called.
    pub fn new(initial: T) -> Self {
        let data = Data {
            anchors: Vec::new(),
            target: initial,
            settled: initial,
            motion: Motion::Snap,
            dragged: false,
            threshold: |distance| distance / 2.0,
            fling: 125.0,
        };
        Self { offset: Anim::new(0.0), data: State::new(data) }
    }

    pub(crate) fn dispose(self) {
        self.offset.dispose();
        self.data.dispose();
    }

    /// Sets when a released drag goes on to the next place.
    ///
    /// This happens if it has covered at least `threshold(distance)` of the `distance` in dp to it,
    /// or if it is at least as fast as `fling` dp per second. The default is half of the distance
    /// and 125 dp per second.
    pub fn thresholds(self, threshold: fn(f32) -> f32, fling: f32) -> Self {
        self.quietly(|data| (data.threshold, data.fling) = (threshold, fling));
        self
    }

    fn quietly<R>(self, f: impl FnOnce(&mut Data<T>) -> R) -> Option<R> {
        self.data.update_quietly(f)
    }

    /// Returns the current offset in dp and subscribes the reader to it.
    pub fn offset(self) -> f32 {
        self.offset.get()
    }

    /// Returns the animated value behind the offset.
    pub fn anim(self) -> Anim<f32> {
        self.offset
    }

    /// Returns the offset of a place in dp, or `None` if there is no such place.
    pub fn offset_of(self, value: T) -> Option<f32> {
        self.data.with(|data| data.offset_of(value))
    }

    /// Returns the place that is closest during a drag, or to which the position moves.
    pub fn target(self) -> T {
        self.data.with(|data| data.target)
    }

    /// Returns the place where the position has last come to rest.
    pub fn settled(self) -> T {
        self.data.with(|data| data.settled)
    }

    /// Returns whether a drag is going on. The caller is not updated when this changes.
    pub fn is_dragged(self) -> bool {
        self.data.peek_with(|data| data.dragged)
    }

    /// Returns the progress between two places, in `0.0..=1.0`.
    ///
    /// It is `1.0` if both are at the same offset or one of them does not exist.
    pub fn progress(self, from: T, to: T) -> f32 {
        let ends = self.data.with(|data| (data.offset_of(from), data.offset_of(to)));
        match ends {
            (Some(from), Some(to)) if from != to => {
                ((self.offset() - from) / (to - from)).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    /// Sets the places and their offsets in dp. The position follows the place where it is.
    ///
    /// If that place is gone, the closest one is taken. An empty list is ignored.
    pub fn set_anchors(self, anchors: impl IntoIterator<Item = (T, f32)>) {
        let anchors: Vec<_> = anchors.into_iter().collect();
        if anchors.is_empty() || self.data.peek_with(|data| data.anchors == anchors) {
            return;
        }
        let offset = self.offset.peek();
        let next = self.data.change(|data| {
            let is_first = std::mem::replace(&mut data.anchors, anchors).is_empty();
            let found = data.offset_of(data.target).map(|at| (data.target, at));
            let first = data.anchors[0];
            let (target, at) =
                found.or_else(|| data.closest(offset).filter(|_| !is_first)).unwrap_or(first);
            data.target = target;
            (at, data.motion, data.dragged)
        });
        match next {
            Some((_, _, true)) => self.offset.snap_to(self.clamp(offset)),
            Some((at, motion, false)) if self.offset.is_running() => self.go(at, motion),
            Some((at, ..)) => {
                self.offset.snap_to(at);
                self.settle();
            }
            None => {}
        }
    }

    fn clamp(self, offset: f32) -> f32 {
        self.data.peek_with(|data| {
            let offsets = data.anchors.iter().map(|a| a.1);
            let max = offsets.clone().fold(f32::NEG_INFINITY, f32::max);
            offset.min(max).max(offsets.fold(f32::INFINITY, f32::min))
        })
    }

    fn set_target(self, target: T, dragged: bool) {
        self.quietly(|data| data.dragged = dragged);
        if self.data.peek_with(|data| data.target != target) {
            self.data.update(|data| data.target = target);
        }
    }

    fn settle(self) {
        if self.data.is_alive() && self.data.peek_with(|data| data.settled != data.target) {
            self.data.update(|data| data.settled = data.target);
        }
    }

    fn go(self, to: f32, motion: Motion) {
        self.quietly(|data| data.motion = motion);
        self.offset.animate_to_then(to, motion, move || self.settle());
    }

    /// Moves to a place.
    pub fn animate_to(self, target: T, motion: Motion) {
        self.set_target(target, false);
        if let Some(to) = self.data.peek_with(|data| data.offset_of(target)) {
            self.go(to, motion);
        }
    }

    /// Jumps to a place.
    pub fn snap_to(self, target: T) {
        self.animate_to(target, Motion::Snap);
    }

    /// Moves by `delta` dp, at most to the outermost places, and returns the distance that was
    /// possible.
    pub fn drag(self, delta: f32) -> f32 {
        if self.data.peek_with(|data| data.anchors.is_empty()) {
            return 0.0;
        }
        let old = self.offset.peek();
        let new = self.clamp(old + delta);
        self.offset.snap_to(new);
        if let Some((target, _)) = self.data.peek_with(|data| data.closest(new)) {
            self.set_target(target, true);
        }
        new - old
    }

    /// Ends a drag, moves to the place chosen by [`thresholds`](Self::thresholds) and returns it.
    ///
    /// `velocity` is in dp per second.
    pub fn release(self, velocity: f32, motion: Motion) -> T {
        let offset = self.offset.peek();
        if let Some((target, to)) = self.data.peek_with(|data| data.after_drag(offset, velocity)) {
            self.set_target(target, false);
            self.quietly(|data| data.motion = motion);
            self.offset.land_at(to, velocity, motion, move || self.settle());
        }
        self.data.peek_with(|data| data.target)
    }

    /// Creates the [`Drag`] that moves this position along `axis` and releases it with `motion`.
    ///
    /// With `rtl`, horizontal offsets grow to the left.
    pub fn draggable(self, axis: Axis, rtl: bool, motion: Motion) -> Drag {
        let along = move |p: crate::Point| match axis {
            Axis::Horizontal if rtl => -p.x,
            Axis::Horizontal => p.x,
            Axis::Vertical => p.y,
        };
        Drag::new(axis, move |event| {
            self.drag(along(event.delta));
        })
        .on_end(move |velocity| {
            self.release(along(velocity), motion);
        })
    }
}
