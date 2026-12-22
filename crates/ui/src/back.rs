use std::rc::Rc;

use crate::motion::{Anim, Motion};
use crate::state::State;
use crate::tree::{Core, NodeId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BackEvent {
    Drag { progress: f32, from_left: bool, y: f32 },
    Cancel,
    Commit,
}

#[derive(Clone, Copy, PartialEq)]
pub struct BackGesture {
    progress: Anim<f32>,
    finger: State<Finger>,
}

#[derive(Clone, Copy, PartialEq)]
struct Finger {
    from_left: bool,
    y: f32,
    dy: f32,
    is_down: bool,
}

impl BackGesture {
    pub(crate) fn new() -> Self {
        let finger = Finger { from_left: true, y: 0.0, dy: 0.0, is_down: false };
        Self { progress: Anim::new(0.0), finger: State::new(finger) }
    }

    pub(crate) fn dispose(self) {
        self.progress.dispose();
        self.finger.dispose();
    }

    pub fn progress(self) -> f32 {
        self.progress.get()
    }

    pub fn is_active(self) -> bool {
        self.finger.get().is_down
    }

    pub fn is_from_left(self) -> bool {
        self.finger.get().from_left
    }

    pub fn y(self) -> f32 {
        self.finger.get().y
    }

    pub fn dy(self) -> f32 {
        self.finger.get().dy
    }

    fn follow(self, event: BackEvent) {
        match event {
            BackEvent::Drag { progress, from_left, y } => {
                let last = self.finger.peek();
                let dy = if last.is_down { last.dy + y - last.y } else { 0.0 };
                self.finger.set(Finger { from_left, y, dy, is_down: true });
                self.progress.snap_to(progress);
            }
            BackEvent::Cancel | BackEvent::Commit => {
                self.finger.set(Finger { is_down: false, ..self.finger.peek() });
                self.progress.animate_to(0.0, Motion::DEFAULT);
            }
        }
    }
}

pub(crate) struct BackHandler {
    pub node: NodeId,
    pub enabled: bool,
    pub gesture: BackGesture,
    pub run: Rc<dyn Fn()>,
}

enum Target {
    Handler(usize),
    Popup(Rc<dyn Fn()>),
    Blocked,
}

impl Core {
    fn back_target(&self) -> Option<Target> {
        let place = |handler: &BackHandler| self.place_of(handler.node);
        let mut handlers: Vec<_> =
            self.backs.iter().enumerate().filter(|(_, h)| h.enabled).collect();
        handlers.sort_by_cached_key(|(i, handler)| (place(handler).1, *i));
        let last_in = |popup: Option<NodeId>| {
            let inside = handlers.iter().rev().find(|(_, handler)| place(handler).0 == popup);
            inside.map(|(i, _)| Target::Handler(*i))
        };
        for (id, popup) in self.active_popups().rev() {
            if let Some(target) = last_in(Some(id)) {
                return Some(target);
            }
            if let Some(on_dismiss) = popup.on_dismiss.as_ref().filter(|_| !popup.is_hint) {
                return Some(Target::Popup(on_dismiss.clone()));
            }
            if popup.modal {
                return Some(Target::Blocked);
            }
        }
        last_in(None)
    }

    fn place_of(&self, mut id: NodeId) -> (Option<NodeId>, Vec<usize>) {
        let mut path = Vec::new();
        while let Some(node) = self.get(id) {
            if node.popup.is_some() {
                path.reverse();
                return (Some(id), path);
            }
            if let Some(parent) = self.get(node.parent) {
                path.extend(parent.children.iter().position(|child| *child == id));
            }
            id = node.parent;
        }
        path.reverse();
        (None, path)
    }

    pub fn can_go_back(&self) -> bool {
        self.back_target().is_some()
    }

    pub fn back(&mut self, event: BackEvent) -> bool {
        let mut hints = Vec::new();
        if event == BackEvent::Commit {
            let popups = self.active_popups().filter(|(_, popup)| popup.is_hint);
            hints.extend(popups.filter_map(|(_, popup)| popup.on_dismiss.clone()));
        }
        hints.iter().for_each(|on_dismiss| on_dismiss());
        match self.back_target() {
            None => return !hints.is_empty(),
            Some(Target::Handler(i)) => {
                let handler = &self.backs[i];
                handler.gesture.follow(event);
                if event == BackEvent::Commit {
                    let run = handler.run.clone();
                    run();
                }
            }
            Some(Target::Popup(on_dismiss)) if event == BackEvent::Commit => on_dismiss(),
            Some(Target::Popup(_) | Target::Blocked) => {}
        }
        true
    }
}
