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

/// A value that the interface reads and that updates the interface when it changes.
///
/// A state belongs to the thread that created it. The handle is `Copy`, so closures can take it.
/// Reading the value with [`get`](Self::get) or [`with`](Self::with) while the interface is built,
/// laid out or drawn subscribes that part of the interface to the state. When the value changes,
/// only the subscribed parts run again.
///
/// States usually come from [`Ui::remember`](crate::Ui::remember), which removes them when their
/// place leaves the interface.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let count = ui.remember(|| 0);
/// let click = Click::new(ui.interaction(), move || count.update(|count| *count += 1));
/// Row::new().modifier(Modifier::new().click(click)).show(ui, |ui| {
///     let text = format!("{} clicks", count.get());
///     ui.text_node(Modifier::new(), TextSpec::new(text, TextStyle::default()), Color::BLACK);
/// });
/// # }
/// ```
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
    /// Creates a state that lives as long as the thread, for example for data of the whole
    /// application.
    ///
    /// Inside the interface, use [`Ui::remember`](crate::Ui::remember) instead.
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

    /// Calls `f` with the value without cloning it and subscribes the reader to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the state has left the interface.
    #[track_caller]
    pub fn with<R>(self, f: impl FnOnce(&T) -> R) -> R {
        let cell = self.cell(true).expect("state was read after its owner left the composition");
        let value = cell.borrow();
        f(&value)
    }

    /// Returns the value and subscribes the reader to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the state has left the interface.
    #[track_caller]
    pub fn get(self) -> T
    where
        T: Clone,
    {
        self.with(T::clone)
    }

    /// Returns the value without subscribing to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the state has left the interface.
    #[track_caller]
    pub fn peek(self) -> T
    where
        T: Clone,
    {
        self.peek_with(T::clone)
    }

    /// Calls `f` with the value without cloning it and without subscribing to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the state has left the interface.
    #[track_caller]
    pub fn peek_with<R>(self, f: impl FnOnce(&T) -> R) -> R {
        let cell = self.cell(false).expect("state was read after its owner left the composition");
        let value = cell.borrow();
        f(&value)
    }

    /// Returns whether the state still exists. It ends when its place leaves the interface.
    pub fn is_alive(self) -> bool {
        self.cell(false).is_some()
    }

    /// Replaces the value and updates its readers if the new value differs from the old one.
    ///
    /// Does nothing if the state no longer exists.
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

    /// Changes the value in place and updates its readers, even if the value stays the same.
    ///
    /// Does nothing if the state no longer exists.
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
    /// Switches between `true` and `false`.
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

/// Runs `f` so that the states it reads do not subscribe the caller.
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

/// A value that is constant, comes from a [`State`] or is computed when it is needed.
///
/// Methods that take `impl Into<Val<T>>` accept a plain value, a [`State`] or an
/// [`Anim`](crate::Anim). With a state, an animation or a function, a change updates only the
/// layout or the drawing that uses the value. The function that builds the interface does not run
/// again.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_on = ui.remember(|| false);
/// let alpha = Val::new(move || if is_on.get() { 1.0 } else { 0.4 });
/// ui.space(Modifier::new().square(48.0).alpha(alpha).background(Color::BLACK, 8.0));
/// # }
/// ```
pub enum Val<T: 'static> {
    /// A value that does not change.
    Const(T),
    /// The current value of a state.
    State(State<T>),
    /// The result of a function, which is called every time the value is needed.
    Fn(Rc<dyn Fn() -> T>),
}

impl<T: Clone> Val<T> {
    /// Creates a value that `f` computes. It is up to date with all states that `f` reads.
    pub fn new(f: impl Fn() -> T + 'static) -> Self {
        Self::Fn(Rc::new(f))
    }

    /// Returns the current value and subscribes the reader to the states behind it.
    pub fn get(&self) -> T {
        match self {
            Self::Const(value) => value.clone(),
            Self::State(state) => state.get(),
            Self::Fn(f) => f(),
        }
    }

    /// Converts the value with `f`.
    ///
    /// A constant is converted immediately, everything else each time it is read.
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
