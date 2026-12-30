use std::any::Any;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;

use smallvec::SmallVec;

use crate::tree::NodeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Compose,
    Layout,
    Draw,
    Watch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Observer {
    pub root: u32,
    pub node: NodeId,
    pub phase: Phase,
}

struct Slot {
    generation: u32,
    value: Option<Rc<dyn Any>>,
    observers: SmallVec<[Observer; 2]>,
}

#[derive(Default)]
struct Store {
    slots: RefCell<Vec<Slot>>,
    free: RefCell<Vec<u32>>,
    observer: Cell<Option<Observer>>,
    invalid: RefCell<Vec<Observer>>,
    retired: RefCell<Vec<(u32, NodeId)>>,
}

thread_local! {
    static STORE: Store = Store::default();
}

#[doc(alias = "MutableState")]
#[doc(alias = "mutableStateOf")]
pub struct State<T: 'static> {
    index: u32,
    generation: u32,
    marker: PhantomData<*const T>,
}

impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for State<T> {}

impl<T> PartialEq for State<T> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}

impl<T> std::fmt::Debug for State<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "State#{}.{}", self.index, self.generation)
    }
}

impl<T: 'static> State<T> {
    pub fn new(value: T) -> Self {
        STORE.with(|store| {
            let value: Option<Rc<dyn Any>> = Some(Rc::new(RefCell::new(value)));
            let mut slots = store.slots.borrow_mut();
            let index = match store.free.borrow_mut().pop() {
                Some(index) => {
                    slots[index as usize].value = value;
                    index
                }
                None => {
                    slots.push(Slot { generation: 0, value, observers: SmallVec::new() });
                    slots.len() as u32 - 1
                }
            };
            let generation = slots[index as usize].generation;
            Self { index, generation, marker: PhantomData }
        })
    }

    fn cell(self, subscribe: bool) -> Option<Rc<RefCell<T>>> {
        STORE.with(|store| {
            let mut slots = store.slots.borrow_mut();
            let slot = &mut slots[self.index as usize];
            if slot.generation != self.generation {
                return None;
            }
            if subscribe
                && let Some(observer) = store.observer.get()
                && !slot.observers.contains(&observer)
            {
                slot.observers.push(observer);
            }
            slot.value.clone()?.downcast().ok()
        })
    }

    #[track_caller]
    pub fn with<R>(self, f: impl FnOnce(&T) -> R) -> R {
        let cell = self.cell(true).expect("state was read after its owner left the composition");
        let value = cell.borrow();
        f(&value)
    }

    #[track_caller]
    pub fn get(self) -> T
    where
        T: Clone,
    {
        self.with(T::clone)
    }

    #[track_caller]
    pub fn peek(self) -> T
    where
        T: Clone,
    {
        self.peek_with(T::clone)
    }

    #[track_caller]
    pub fn peek_with<R>(self, f: impl FnOnce(&T) -> R) -> R {
        let cell = self.cell(false).expect("state was read after its owner left the composition");
        let value = cell.borrow();
        f(&value)
    }

    pub fn is_alive(self) -> bool {
        self.cell(false).is_some()
    }

    pub fn set(self, value: T)
    where
        T: PartialEq,
    {
        let Some(cell) = self.cell(false) else { return };
        if *cell.borrow() != value {
            let _old = cell.replace(value);
            self.invalidate();
        }
    }

    pub(crate) fn set_quietly(self, value: T) {
        if let Some(cell) = self.cell(false) {
            cell.replace(value);
        }
    }

    pub(crate) fn update_quietly<R>(self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        Some(f(&mut self.cell(false)?.borrow_mut()))
    }

    pub fn update(self, f: impl FnOnce(&mut T)) {
        self.change(f);
    }

    pub(crate) fn change<R>(self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let cell = self.cell(false)?;
        let result = f(&mut cell.borrow_mut());
        self.invalidate();
        Some(result)
    }

    fn invalidate(self) {
        STORE.with(|store| {
            let observers = {
                let mut slots = store.slots.borrow_mut();
                std::mem::take(&mut slots[self.index as usize].observers)
            };
            store.invalid.borrow_mut().extend(observers);
        });
    }

    pub(crate) fn dispose(self) {
        let value = STORE.with(|store| {
            let mut slots = store.slots.borrow_mut();
            let slot = &mut slots[self.index as usize];
            if slot.generation != self.generation {
                return None;
            }
            slot.generation += 1;
            slot.observers.clear();
            store.free.borrow_mut().push(self.index);
            slot.value.take()
        });
        drop(value);
    }

    pub(crate) fn has_observers(self) -> bool {
        STORE.with(|store| {
            let slots = store.slots.borrow();
            let slot = &slots[self.index as usize];
            slot.generation == self.generation && !slot.observers.is_empty()
        })
    }
}

impl State<bool> {
    pub fn toggle(self) {
        self.update(|value| *value = !*value);
    }
}

pub(crate) fn observe<R>(observer: Option<Observer>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Observer>);
    impl Drop for Restore {
        fn drop(&mut self) {
            STORE.with(|store| store.observer.set(self.0));
        }
    }
    let _restore = Restore(STORE.with(|store| store.observer.replace(observer)));
    f()
}

pub fn untracked<R>(f: impl FnOnce() -> R) -> R {
    observe(None, f)
}

pub(crate) fn retire(root: u32, node: NodeId) {
    STORE.with(|store| {
        let mut retired = store.retired.borrow_mut();
        retired.push((root, node));
        let mut slots = store.slots.borrow_mut();
        if retired.len() < 1024.max(slots.len() / 4) {
            return;
        }
        let gone: std::collections::HashSet<_> = retired.drain(..).collect();
        for slot in slots.iter_mut().filter(|slot| !slot.observers.is_empty()) {
            slot.observers.retain(|o| o.phase == Phase::Watch || !gone.contains(&(o.root, o.node)));
        }
    });
}

pub(crate) fn take_invalidations(root: u32, out: &mut Vec<Observer>) {
    STORE.with(|store| {
        store.invalid.borrow_mut().retain(|observer| {
            if observer.root == root {
                out.push(*observer);
            }
            observer.root != root
        });
    });
}

pub(crate) fn has_invalidations(root: u32) -> bool {
    STORE.with(|store| store.invalid.borrow().iter().any(|o| o.root == root))
}

pub enum Val<T: 'static> {
    Const(T),
    State(State<T>),
    Fn(Rc<dyn Fn() -> T>),
}

impl<T: Clone> Val<T> {
    pub fn new(f: impl Fn() -> T + 'static) -> Self {
        Self::Fn(Rc::new(f))
    }

    pub fn get(&self) -> T {
        match self {
            Self::Const(value) => value.clone(),
            Self::State(state) => state.get(),
            Self::Fn(f) => f(),
        }
    }

    pub fn map<U: Clone>(self, f: impl Fn(T) -> U + 'static) -> Val<U> {
        match self {
            Self::Const(value) => Val::Const(f(value)),
            other => Val::new(move || f(other.get())),
        }
    }
}

impl<T: Clone> Clone for Val<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Const(value) => Self::Const(value.clone()),
            Self::State(state) => Self::State(*state),
            Self::Fn(f) => Self::Fn(f.clone()),
        }
    }
}

impl<T: PartialEq> PartialEq for Val<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Const(a), Self::Const(b)) => a == b,
            (Self::State(a), Self::State(b)) => a == b,
            (Self::Fn(a), Self::Fn(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Val<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Const(value) => value.fmt(f),
            Self::State(state) => state.fmt(f),
            Self::Fn(_) => f.write_str("Fn"),
        }
    }
}

impl<T> From<T> for Val<T> {
    fn from(value: T) -> Self {
        Self::Const(value)
    }
}

impl<T> From<State<T>> for Val<T> {
    fn from(state: State<T>) -> Self {
        Self::State(state)
    }
}
