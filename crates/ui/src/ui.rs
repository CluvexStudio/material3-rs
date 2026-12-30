use std::any::{Any, TypeId};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::{Arc, Weak};

use material3_render::Color;

use crate::anchored::Anchored;
use crate::back::{BackGesture, BackHandler};
use crate::hinge::Hinge;
use crate::input::Interaction;
use crate::layout::{Measure, Policy};
use crate::lazy::Items;
use crate::modifier::{Insets, Mod, Modifier, TOUCH_TARGET};
use crate::motion::{Anim, Animate, Motion};
use crate::popup::Popup;
use crate::scroll::{ScrollState, Scroller};
use crate::state::{Phase, State, Val, observe, untracked};
use crate::tasks::{self, Sender};
use crate::text::{Fonts, TextSpec};
use crate::text_input::{TextInput, TextState};
use crate::text_tools;
use crate::tree::{Core, Frame, NodeId, Remembered, Scope, Slot, TextNode, TouchTargets};

pub struct Ui<'a> {
    pub(crate) core: &'a mut Core,
}

fn mix(a: u64, b: u64) -> u64 {
    (a.rotate_left(23) ^ b).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub(crate) fn site(at: &Location<'_>) -> u64 {
    let file = at.file().as_bytes();
    let tail = file.len().saturating_sub(16);
    let hash =
        file[tail..].iter().fold(file.len() as u64, |hash, &b| (hash << 5) ^ hash ^ b as u64);
    mix(hash, (at.line() as u64) << 32 | at.column() as u64)
}

struct Owned<T: 'static>(State<T>);

impl<T> Remembered for Owned<T> {
    fn dispose(self: Box<Self>) {
        self.0.dispose();
    }
}

struct OwnedWith<D, T: 'static>(D, State<T>);

impl<D: 'static, T> Remembered for OwnedWith<D, T> {
    fn dispose(self: Box<Self>) {
        self.1.dispose();
    }
}

struct Memo<D, T>(D, Rc<T>);

impl<D: 'static, T: 'static> Remembered for Memo<D, T> {}

struct Animation<T: 'static>(Anim<T>, T);

impl<T: Animate> Remembered for Animation<T> {
    fn dispose(self: Box<Self>) {
        self.0.dispose();
    }
}

struct Provided<T>(Rc<T>);

impl<T: 'static> Remembered for Provided<T> {}

struct Deps<D>(D);

impl<D: 'static> Remembered for Deps<D> {}

struct OnDispose(Option<Box<dyn FnOnce()>>);

impl Remembered for OnDispose {
    fn leave(&mut self, core: &mut Core) {
        core.effects.extend(self.0.take());
    }
}

struct Launched<D>(Option<D>, usize);

impl<D: 'static> Remembered for Launched<D> {
    fn leave(&mut self, core: &mut Core) {
        core.tasks.cancel(self.1);
    }
}

struct Receiving(Option<usize>);

impl Remembered for Receiving {
    fn leave(&mut self, core: &mut Core) {
        self.0.into_iter().for_each(|id| core.tasks.cancel(id));
    }
}

struct Loading<D, T: 'static> {
    inputs: D,
    result: State<Option<T>>,
    wanted: Arc<()>,
}

impl<D: 'static, T> Remembered for Loading<D, T> {
    fn dispose(self: Box<Self>) {
        self.result.dispose();
    }
}

impl Remembered for TextState {
    fn dispose(self: Box<Self>) {
        TextState::dispose(*self);
    }
}

struct GoingBack(BackGesture);

impl Remembered for GoingBack {
    fn leave(&mut self, core: &mut Core) {
        core.backs.retain(|handler| handler.gesture != self.0);
    }

    fn dispose(self: Box<Self>) {
        self.0.dispose();
    }
}

struct StatusBar(State<bool>);

impl Remembered for StatusBar {
    fn leave(&mut self, core: &mut Core) {
        core.status_bars.retain(|is_dark| *is_dark != self.0);
    }
}

struct Watching(NodeId);

impl Remembered for Watching {
    fn leave(&mut self, core: &mut Core) {
        core.remove_watcher(self.0);
    }
}

impl Remembered for ScrollState {
    fn dispose(self: Box<Self>) {
        ScrollState::dispose(*self);
    }
}

impl<T: Copy + PartialEq> Remembered for Anchored<T> {
    fn dispose(self: Box<Self>) {
        Anchored::dispose(*self);
    }
}

impl Remembered for Interaction {
    fn dispose(self: Box<Self>) {
        Interaction::dispose(*self);
    }
}

#[derive(PartialEq)]
struct SafeArea(Option<Insets>);

impl Ui<'_> {
    #[track_caller]
    pub fn key<R>(&mut self, key: impl Hash, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        self.salted(mix(site(Location::caller()), hasher.finish()), content)
    }

    #[doc(alias = "Composable")]
    #[track_caller]
    pub fn component<R>(&mut self, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.salted(site(Location::caller()), content)
    }

    fn salted<R>(&mut self, salt: u64, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let outer = self.frame().salt;
        self.frame().salt = mix(outer, salt);
        let result = content(self);
        self.frame().salt = outer;
        result
    }

    fn frame(&mut self) -> &mut Frame {
        self.core.frames.last_mut().expect("the UI is only built while composing")
    }

    fn enter(&mut self, key: u64) -> (NodeId, bool) {
        let frame = self.frame();
        let key = mix(frame.salt, key);
        let (parent, at) = (frame.node, frame.next_child);
        frame.next_child += 1;
        let siblings = &self.core.node(parent).children[at..];
        let found = siblings.iter().position(|&child| self.core.node(child).key == key);
        if found != Some(0) {
            self.frame().changed = true;
        }
        let id = match found {
            Some(ahead) => {
                let siblings = &mut self.core.node_mut(parent).children[at..=at + ahead];
                siblings.rotate_right(1);
                siblings[0]
            }
            None => {
                let id = self.core.create(key, parent);
                self.core.node_mut(parent).children.insert(at, id);
                id
            }
        };
        self.core.frames.push(Frame::new(id));
        (id, found.is_none())
    }

    #[track_caller]
    pub fn layout(
        &mut self,
        modifier: Modifier,
        measure: impl Measure + 'static,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        self.node(modifier, Policy::Custom(Rc::new(measure)), content);
    }

    #[track_caller]
    pub(crate) fn node<R>(
        &mut self,
        modifier: Modifier,
        policy: Policy,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let (id, _) = self.enter(site(Location::caller()));
        self.core.configure(id, modifier, policy);
        let result = content(self);
        self.core.leave();
        result
    }

    #[doc(alias = "BasicText")]
    #[track_caller]
    pub fn text_node(&mut self, modifier: Modifier, spec: TextSpec, color: impl Into<Val<Color>>) {
        self.text_with(modifier, spec, color, |_| ());
    }

    #[track_caller]
    pub fn text_with(
        &mut self,
        modifier: Modifier,
        mut spec: TextSpec,
        color: impl Into<Val<Color>>,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        spec.rtl = self.core.rtl;
        if let Some(style) = &spec.live_style {
            spec.style = untracked(|| style.get());
        }
        let (id, _) = self.enter(site(Location::caller()));
        self.core.configure(id, modifier, Policy::Text);
        let color = color.into();
        let node = self.core.node_mut(id);
        match &mut node.text {
            Some(text) if text.spec == spec => text.color = color,
            text => {
                *text = Some(Box::new(TextNode::new(spec, color)));
                self.core.mark_layout(id);
            }
        }
        content(self);
        self.core.leave();
    }

    #[doc(alias = "BasicTextField")]
    #[track_caller]
    pub fn text_input(&mut self, modifier: Modifier, input: TextInput) {
        self.text_input_with(modifier, input, |_| ());
    }

    #[track_caller]
    pub fn text_input_with(
        &mut self,
        mut modifier: Modifier,
        mut input: TextInput,
        content: impl FnOnce(&mut Ui<'_>),
    ) {
        input.rtl = self.core.rtl;
        let input = Rc::new(input);
        if !input.is_label {
            let scroller = Scroller::new(input.scroll(), input.axis()).enabled(input.enabled);
            modifier = modifier.scroller(scroller.overscroll(false));
        }
        modifier.mods.push(Mod::TextInput(input.clone()));
        self.node(modifier, Policy::Editor(input.clone()), |ui| {
            content(ui);
            text_tools::show(ui, input);
        });
    }

    pub(crate) fn popup(&mut self, key: u64, popup: Rc<Popup>, content: impl FnOnce(&mut Ui<'_>)) {
        let (id, _) = self.enter(key);
        self.core.configure(id, Modifier::new(), Policy::Box(crate::Align::TOP_START, false));
        let safe_area = SafeArea((!popup.fill).then_some(Insets::ZERO));
        let new = self.core.node_mut(id).popup.replace(popup).is_none();
        if new {
            self.core.popups.push(id);
            self.core.node_mut(id).constraints = None;
        }
        self.provide(safe_area, content);
        self.core.leave();
    }

    pub(crate) fn lazy(&mut self, key: u64, modifier: Modifier, measure: impl Measure + 'static) {
        let (id, _) = self.enter(key);
        self.core.configure(id, modifier, Policy::Custom(Rc::new(measure)));
        self.core.frames.pop();
    }

    #[track_caller]
    pub fn scope(&mut self, content: impl Fn(&mut Ui<'_>) + 'static) {
        let (id, _) = self.enter(site(Location::caller()));
        self.core.configure(id, Modifier::new(), Policy::Group);
        self.core.set_scope(id, Rc::new(content));
        self.core.run_scope(id);
        self.core.leave();
    }

    #[track_caller]
    pub fn scope_with<D: PartialEq + 'static>(
        &mut self,
        inputs: D,
        content: impl Fn(&mut Ui<'_>, &D) + 'static,
    ) {
        let key = site(Location::caller());
        let inputs = Rc::new(inputs);
        let slot = self.slot(mix(key, 1), |_| Deps(inputs.clone())).0;
        let same = Rc::ptr_eq(&slot.0, &inputs) || *slot.0 == *inputs;
        slot.0 = inputs.clone();
        let (id, fresh) = self.enter(key);
        let unchanged = same && !fresh && self.core.is_scope_current(id);
        if unchanged {
            self.core.frames.pop();
            return;
        }
        self.core.configure(id, Modifier::new(), Policy::Group);
        self.core.set_scope(id, Rc::new(move |ui: &mut Ui<'_>| content(ui, &inputs)));
        self.core.run_scope(id);
        self.core.leave();
    }

    pub(crate) fn slot<T: Remembered>(
        &mut self,
        key: u64,
        init: impl FnOnce(&mut Core) -> T,
    ) -> (&mut T, bool) {
        let frame = self.frame();
        let key = mix(frame.salt, key);
        let (node, at) = (frame.node, frame.next_slot);
        frame.next_slot += 1;
        let slots = &mut self.core.node_mut(node).slots[at..];
        let is_match = |slot: &Slot| slot.key == key && (&*slot.value as &dyn Any).is::<T>();
        let found = slots.iter().position(is_match);
        match found {
            Some(ahead) => slots[..=ahead].rotate_right(1),
            None => {
                let value = Box::new(init(self.core));
                self.core.node_mut(node).slots.insert(at, Slot { key, value });
            }
        }
        let value = &mut *self.core.node_mut(node).slots[at].value;
        let value = (value as &mut dyn Any).downcast_mut().expect("checked above");
        (value, found.is_none())
    }

    #[doc(alias = "mutableStateOf")]
    #[track_caller]
    pub fn remember<T: 'static>(&mut self, init: impl FnOnce() -> T) -> State<T> {
        let key = site(Location::caller());
        self.slot(key, |_| Owned(State::new(untracked(init)))).0.0
    }

    #[track_caller]
    pub fn remember_with<D: PartialEq + 'static, T: 'static>(
        &mut self,
        inputs: D,
        init: impl FnOnce(&D) -> T,
    ) -> State<T> {
        let key = site(Location::caller());
        let mut init = Some(init);
        let mut make = |inputs: &D| {
            let init = init.take().expect("called once");
            State::new(untracked(|| init(inputs)))
        };
        let mut inputs = Some(inputs);
        let (slot, fresh) = self.slot(key, |_| {
            let inputs = inputs.take().expect("called once");
            let state = make(&inputs);
            OwnedWith(inputs, state)
        });
        if !fresh
            && let Some(inputs) = inputs
            && slot.0 != inputs
        {
            slot.1.dispose();
            slot.1 = make(&inputs);
            slot.0 = inputs;
        }
        slot.1
    }

    #[track_caller]
    pub fn memo<D: PartialEq + 'static, T: 'static>(
        &mut self,
        inputs: D,
        compute: impl FnOnce(&D) -> T,
    ) -> Rc<T> {
        let key = site(Location::caller());
        let frame = self.frame();
        let (slot_key, node, at) = (mix(frame.salt, key), frame.node, frame.next_slot);
        let cached =
            self.core.node(node).slots[at..].iter().find(|s| s.key == slot_key).and_then(|slot| {
                let memo = (&*slot.value as &dyn Any).downcast_ref::<Memo<D, T>>()?;
                (memo.0 == inputs).then(|| memo.1.clone())
            });
        let value = cached.unwrap_or_else(|| Rc::new(compute(&inputs)));
        let copy = value.clone();
        let mut inputs = Some(inputs);
        let slot = self.slot(key, |_| Memo(inputs.take().expect("called once"), copy)).0;
        if let Some(inputs) = inputs {
            *slot = Memo(inputs, value.clone());
        }
        value
    }

    #[track_caller]
    pub fn anim<T: Animate>(&mut self, init: T) -> Anim<T> {
        let key = site(Location::caller());
        self.slot(key, |_| Animation(Anim::new(init.clone()), init)).0.0
    }

    #[track_caller]
    pub fn anchored<T: Copy + PartialEq + 'static>(&mut self, initial: T) -> Anchored<T> {
        let key = site(Location::caller());
        *self.slot(key, |_| Anchored::new(initial)).0
    }

    #[doc(alias = "animateFloatAsState")]
    #[doc(alias = "animateDpAsState")]
    #[doc(alias = "animateColorAsState")]
    #[track_caller]
    pub fn animate<T: Animate>(&mut self, target: T, motion: Motion) -> Anim<T> {
        let key = site(Location::caller());
        let slot = self.slot(key, |_| Animation(Anim::new(target.clone()), target.clone())).0;
        if slot.1 != target {
            slot.1 = target.clone();
            slot.0.animate_to(target, motion);
        }
        slot.0
    }

    #[track_caller]
    pub fn follow<T: Animate>(&mut self, target: Val<T>, motion: Motion) -> Anim<T> {
        self.component(|ui| {
            let value = ui.anim(untracked(|| target.get()));
            ui.watch(move || value.animate_to(target.get(), motion));
            value
        })
    }

    #[doc(alias = "AnimatedVisibility")]
    #[track_caller]
    pub fn presence(
        &mut self,
        visible: bool,
        enter: Motion,
        exit: Motion,
        content: impl FnOnce(&mut Ui<'_>, Anim<f32>),
    ) {
        self.component(|ui| {
            let progress = ui.anim(visible as u8 as f32);
            let present = ui.remember(|| visible);
            let shown = visible || (present.peek() && present.get());
            ui.effect(visible, move || {
                if visible {
                    present.set(true);
                    progress.animate_to(1.0, enter);
                } else if progress.peek() > 0.0 {
                    progress.animate_to_then(0.0, exit, move || present.set(false));
                } else {
                    progress.snap_to(0.0);
                    present.set(false);
                }
            });
            if shown {
                content(ui, progress);
            }
        });
    }

    #[doc(alias = "derivedStateOf")]
    #[track_caller]
    pub fn derive<T: PartialEq + 'static>(&mut self, f: impl Fn() -> T + 'static) -> State<T> {
        self.component(|ui| {
            let state = ui.remember(&f);
            ui.watch(move || state.set(f()));
            state
        })
    }

    #[doc(alias = "snapshotFlow")]
    #[track_caller]
    pub fn watch(&mut self, f: impl Fn() + 'static) {
        let key = site(Location::caller());
        let id = self.slot(key, |core| Watching(core.add_watcher())).0.0;
        self.core.watch(id, Rc::new(f));
    }

    #[track_caller]
    pub fn on_change<T: Clone + PartialEq + 'static>(
        &mut self,
        read: impl Fn() -> T + 'static,
        f: impl Fn(T) + 'static,
    ) {
        self.component(|ui| {
            let last = ui.remember(&read);
            ui.watch(move || {
                let now = read();
                if last.peek_with(|last| *last != now) {
                    last.set(now.clone());
                    untracked(|| f(now));
                }
            });
        });
    }

    #[doc(alias = "MutableInteractionSource")]
    #[track_caller]
    pub fn interaction(&mut self) -> Interaction {
        let key = site(Location::caller());
        *self.slot(key, |_| Interaction::new()).0
    }

    pub fn focused(&self) -> Option<Interaction> {
        self.core.focused_interaction()
    }

    #[doc(alias = "rememberScrollState")]
    #[track_caller]
    pub fn scroll_state(&mut self) -> ScrollState {
        let key = site(Location::caller());
        *self.slot(key, |_| ScrollState::new(0.0)).0
    }

    #[doc(alias = "rememberTextFieldState")]
    #[track_caller]
    pub fn text_state(&mut self, init: impl Into<String>) -> TextState {
        *self.slot(site(Location::caller()), |_| TextState::new(init)).0
    }

    #[doc(alias = "LaunchedEffect")]
    #[track_caller]
    pub fn effect<D: PartialEq + 'static>(&mut self, inputs: D, f: impl FnOnce() + 'static) {
        let key = site(Location::caller());
        let mut inputs = Some(inputs);
        let (slot, fresh) = self.slot(key, |_| Deps(inputs.take()));
        let changed = !fresh && slot.0 != inputs;
        if changed {
            slot.0 = inputs;
        }
        if fresh || changed {
            self.core.effects.push(Box::new(f));
        }
    }

    #[doc(alias = "DisposableEffect")]
    #[track_caller]
    pub fn on_dispose(&mut self, f: impl FnOnce() + 'static) {
        self.slot(site(Location::caller()), |_| OnDispose(None)).0.0 = Some(Box::new(f));
    }

    #[doc(alias = "BackHandler")]
    #[doc(alias = "PredictiveBackHandler")]
    #[track_caller]
    pub fn on_back(&mut self, enabled: bool, f: impl Fn() + 'static) -> BackGesture {
        let key = site(Location::caller());
        let node = self.frame().node;
        let gesture = self.slot(key, |_| GoingBack(BackGesture::new())).0.0;
        let handler = BackHandler { node, enabled, gesture, run: Rc::new(f) };
        match self.core.backs.iter_mut().find(|handler| handler.gesture == gesture) {
            Some(old) => *old = handler,
            None => self.core.backs.push(handler),
        }
        gesture
    }

    #[doc(alias = "isAppearanceLightStatusBars")]
    #[track_caller]
    pub fn status_bar(&mut self, is_dark: impl Into<Val<bool>>) {
        let is_dark = is_dark.into();
        self.component(|ui| {
            let is_dark = ui.derive(move || is_dark.get());
            ui.slot(site(Location::caller()), |core| {
                core.status_bars.push(is_dark);
                StatusBar(is_dark)
            });
        });
    }

    #[doc(alias = "LaunchedEffect")]
    #[doc(alias = "rememberCoroutineScope")]
    #[track_caller]
    pub fn launch<D, F>(&mut self, inputs: D, task: impl FnOnce() -> F)
    where
        D: PartialEq + 'static,
        F: Future<Output = ()> + 'static,
    {
        let key = site(Location::caller());
        let mut task = Some(task);
        let mut start = |core: &mut Core| {
            let task = task.take().expect("called once");
            core.tasks.spawn(untracked(task))
        };
        let mut inputs = Some(inputs);
        let (slot, _) = self.slot(key, |core| Launched(inputs.take(), start(core)));
        if inputs.is_none() || slot.0 == inputs {
            return;
        }
        let old = slot.1;
        self.core.tasks.cancel(old);
        let id = start(self.core);
        let node = self.frame().node;
        let at = self.frame().next_slot - 1;
        self.core.node_mut(node).slots[at].value = Box::new(Launched(inputs, id));
    }

    #[doc(alias = "collectAsState")]
    #[track_caller]
    pub fn receiver<T: Send + 'static>(&mut self, f: impl Fn(T) + 'static) -> Sender<T> {
        let receive: Rc<dyn Fn(Box<dyn Any + Send>)> = Rc::new(move |value| {
            if let Ok(value) = value.downcast() {
                f(*value);
            }
        });
        let id = self.slot(site(Location::caller()), |_| Receiving(None)).0.0;
        let id = self.core.tasks.receive(id, receive);
        let node = self.frame().node;
        let at = self.frame().next_slot - 1;
        self.core.node_mut(node).slots[at].value = Box::new(Receiving(Some(id)));
        self.core.tasks.sender(id)
    }

    #[doc(alias = "produceState")]
    #[track_caller]
    pub fn load<D: PartialEq + 'static, T: Send + 'static>(
        &mut self,
        inputs: D,
        f: impl FnOnce() -> T + Send + 'static,
    ) -> State<Option<T>> {
        self.component(|ui| {
            let begin = |inputs| Loading { inputs, result: State::new(None), wanted: Arc::new(()) };
            let mut inputs = Some(inputs);
            let key = site(Location::caller());
            let (slot, mut fresh) = ui.slot(key, |_| begin(inputs.take().expect("called once")));
            if let Some(inputs) = inputs
                && slot.inputs != inputs
            {
                slot.result.dispose();
                *slot = begin(inputs);
                fresh = true;
            }
            let (result, wanted) = (slot.result, Arc::downgrade(&slot.wanted));
            let current = wanted.clone();
            let sender = ui.receiver(move |(job, value): (Weak<()>, T)| {
                if job.ptr_eq(&current) {
                    result.update(|result| *result = Some(value));
                }
            });
            if fresh {
                tasks::run_elsewhere(wanted.clone(), move || sender.send((wanted, f())));
            }
            result
        })
    }

    #[doc(alias = "CompositionLocalProvider")]
    #[track_caller]
    pub fn provide<T: PartialEq + 'static, R>(
        &mut self,
        value: T,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let key = site(Location::caller());
        let mut value = Some(value);
        let slot = self.slot(key, |_| Provided(Rc::new(value.take().expect("called once")))).0;
        if let Some(value) = value
            && *slot.0 != value
        {
            slot.0 = Rc::new(value);
        }
        let value = slot.0.clone();
        self.core.locals.push((TypeId::of::<T>(), value));
        let result = content(self);
        self.core.locals.pop();
        result
    }

    #[doc(alias = "CompositionLocal")]
    pub fn local<T: 'static>(&self) -> Option<Rc<T>> {
        self.core.local()
    }

    pub fn is_rtl(&self) -> bool {
        self.core.rtl
    }

    #[doc(alias = "LocalLayoutDirection")]
    pub fn direction<R>(&mut self, rtl: bool, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let outer = std::mem::replace(&mut self.core.rtl, rtl);
        let result = content(self);
        self.core.rtl = outer;
        result
    }

    pub fn window_size(&self) -> material3_render::Size {
        self.core.window.get()
    }

    pub fn window(&self) -> Val<material3_render::Size> {
        self.core.window.into()
    }

    #[doc(alias = "collectFoldingFeaturesAsState")]
    pub fn hinges(&self) -> Val<Rc<[Hinge]>> {
        self.core.hinges.into()
    }

    #[doc(alias = "WindowInsets")]
    pub fn safe_area(&self) -> Insets {
        if let Some(own) = self.local::<SafeArea>().and_then(|area| area.0) {
            return own;
        }
        let [left, top, right, bottom] = self.core.covered.get();
        let (start, end) = if self.core.rtl { (right, left) } else { (left, right) };
        Insets { start, top, end, bottom }
    }

    #[track_caller]
    pub fn with_safe_area<R>(&mut self, rest: Insets, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.provide(SafeArea(Some(rest)), content)
    }

    #[track_caller]
    pub fn with_touch_space<R>(&mut self, space: f32, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let size = self.local::<TouchTargets>().map_or(TOUCH_TARGET, |targets| targets.0);
        self.provide(TouchTargets((size - space).max(0.0)), content)
    }

    pub fn scale(&self) -> f32 {
        self.core.scale
    }

    pub fn fonts(&mut self) -> &mut Fonts {
        &mut self.core.fonts
    }
}

impl Core {
    pub fn local<T: 'static>(&self) -> Option<Rc<T>> {
        let id = TypeId::of::<T>();
        let (_, value) = self.locals.iter().rev().find(|(ty, _)| *ty == id)?;
        value.clone().downcast().ok()
    }

    pub fn leave(&mut self) {
        let frame = self.frames.pop().expect("calls to enter and leave are balanced");
        let node = self.node_mut(frame.node);
        let children: Vec<_> = node.children.drain(frame.next_child..).collect();
        let slots = node.slots.drain(frame.next_slot..).collect();
        let is_same = children.is_empty() && !frame.changed;
        children.into_iter().for_each(|child| self.dispose(child));
        self.leave_slots(slots);
        if is_same {
            return;
        }
        let is_group = self.node(frame.node).is_group();
        match self.frames.last_mut() {
            Some(parent) if is_group => parent.changed = true,
            _ => self.flatten(self.layout_ancestor(frame.node)),
        }
    }

    pub fn set_scope(&mut self, id: NodeId, content: Rc<dyn Fn(&mut Ui<'_>)>) {
        let (locals, rtl) = (self.locals.clone(), self.rtl);
        let scope = Scope { content, locals, rtl, dirty: false, item: None };
        self.node_mut(id).scope = Some(Box::new(scope));
    }

    pub fn compose_item(
        &mut self,
        list: NodeId,
        key: u64,
        index: usize,
        items: &Items,
        modifier: Modifier,
        policy: Policy,
    ) -> NodeId {
        let existing = self.items.get(&(list, key)).copied();
        if let Some(id) = existing {
            let scope = self.node(id).scope.as_ref().expect("items are scopes");
            let current = scope
                .item
                .as_ref()
                .is_some_and(|(item, i)| *i == index && Rc::ptr_eq(item, &items.item));
            if current && !scope.dirty {
                return id;
            }
        }
        let id = existing.unwrap_or_else(|| {
            let id = self.create(key, list);
            self.items.insert((list, key), id);
            self.node_mut(list).children.push(id);
            id
        });
        let outer = self.laying_out.replace(list);
        let locals = std::mem::replace(&mut self.locals, items.locals.clone());
        let rtl = std::mem::replace(&mut self.rtl, items.rtl);
        let frames = std::mem::replace(&mut self.frames, vec![Frame::new(id)]);
        let item = items.item.clone();
        self.configure(id, modifier, policy);
        self.set_scope(id, Rc::new(move |ui: &mut Ui<'_>| item(ui, index)));
        self.node_mut(id).scope.as_mut().expect("just set").item =
            Some((items.item.clone(), index));
        self.run_scope(id);
        self.leave();
        (self.locals, self.rtl, self.frames) = (locals, rtl, frames);
        self.laying_out = outer;
        id
    }

    pub fn keep_items(&mut self, list: NodeId, items: Vec<NodeId>) {
        let old = std::mem::take(&mut self.node_mut(list).children);
        if old != items {
            let kept: HashSet<NodeId> = items.iter().copied().collect();
            old.into_iter().filter(|id| !kept.contains(id)).for_each(|id| self.dispose(id));
        }
        let node = self.node_mut(list);
        if *node.flat != *items {
            node.flat = items[..].into();
        }
        node.children = items;
    }

    fn is_scope_current(&self, id: NodeId) -> bool {
        let Some(scope) = &self.node(id).scope else { return false };
        !scope.dirty
            && scope.rtl == self.rtl
            && scope.locals.len() == self.locals.len()
            && scope.locals.iter().zip(&self.locals).all(|(a, b)| Rc::ptr_eq(&a.1, &b.1))
    }

    pub fn run_scope(&mut self, id: NodeId) {
        let scope = self.node_mut(id).scope.as_mut().expect("scopes have content");
        scope.dirty = false;
        let content = scope.content.clone();
        let observer = self.observer(id, Phase::Compose);
        observe(Some(observer), || content(&mut Ui { core: self }));
    }

    pub fn recompose(&mut self, id: NodeId) {
        let scope = self.node(id).scope.as_ref().expect("scopes have content");
        let (locals, rtl) = (scope.locals.clone(), scope.rtl);
        let locals = std::mem::replace(&mut self.locals, locals);
        let rtl = std::mem::replace(&mut self.rtl, rtl);
        let frames = std::mem::replace(&mut self.frames, vec![Frame::new(id)]);
        self.run_scope(id);
        self.leave();
        (self.locals, self.rtl, self.frames) = (locals, rtl, frames);
        self.needs_draw = true;
    }
}
