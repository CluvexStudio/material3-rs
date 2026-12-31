use std::any::Any;
use std::cell::RefCell;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use crate::motion::frame_time;

#[derive(Default)]
struct Queue {
    ready: Mutex<Vec<usize>>,
    messages: Mutex<Vec<(usize, Box<dyn Any + Send>)>>,
    wake: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl Queue {
    fn wake(&self) {
        let wake = self.wake.lock().unwrap().clone();
        if let Some(wake) = wake {
            wake();
        }
    }
}

struct TaskWaker {
    id: usize,
    queue: Arc<Queue>,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.queue.ready.lock().unwrap().push(self.id);
        self.queue.wake();
    }
}

type Task = Pin<Box<dyn Future<Output = ()>>>;
type Receiver = Rc<dyn Fn(Box<dyn Any + Send>)>;

#[derive(Default)]
pub(crate) struct Tasks {
    queue: Arc<Queue>,
    next: usize,
    tasks: Vec<(usize, Task)>,
    receivers: Vec<(usize, Receiver)>,
}

impl Tasks {
    pub fn on_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        *self.queue.wake.lock().unwrap() = Some(Arc::new(wake));
    }

    pub fn spawn(&mut self, task: impl Future<Output = ()> + 'static) -> usize {
        self.next += 1;
        self.tasks.push((self.next, Box::pin(task)));
        self.queue.ready.lock().unwrap().push(self.next);
        self.next
    }

    pub fn cancel(&mut self, id: usize) {
        self.tasks.retain(|(i, _)| *i != id);
        self.receivers.retain(|(i, _)| *i != id);
    }

    pub fn receive(&mut self, id: Option<usize>, receiver: Receiver) -> usize {
        if let Some(slot) = self.receivers.iter_mut().find(|(i, _)| Some(*i) == id) {
            slot.1 = receiver;
            return slot.0;
        }
        self.next += 1;
        self.receivers.push((self.next, receiver));
        self.next
    }

    pub fn sender<T>(&self, receiver: usize) -> Sender<T> {
        Sender { queue: self.queue.clone(), receiver, marker: PhantomData }
    }

    pub fn has_work(&self) -> bool {
        !self.queue.ready.lock().unwrap().is_empty()
            || !self.queue.messages.lock().unwrap().is_empty()
    }

    pub fn run(&mut self) {
        let messages = std::mem::take(&mut *self.queue.messages.lock().unwrap());
        for (id, message) in messages {
            if let Some((_, receiver)) = self.receivers.iter().find(|(i, _)| *i == id) {
                receiver.clone()(message);
            }
        }
        let mut ready = std::mem::take(&mut *self.queue.ready.lock().unwrap());
        ready.sort_unstable();
        ready.dedup();
        for id in ready {
            let Some(at) = self.tasks.iter().position(|(i, _)| *i == id) else { continue };
            let waker = Waker::from(Arc::new(TaskWaker { id, queue: self.queue.clone() }));
            let done = self.tasks[at].1.as_mut().poll(&mut Context::from_waker(&waker));
            if done.is_ready() {
                drop(self.tasks.remove(at));
            }
        }
    }
}

/// Sends messages from any thread to the interface, see [`Ui::receiver`](crate::Ui::receiver).
pub struct Sender<T> {
    queue: Arc<Queue>,
    receiver: usize,
    marker: PhantomData<fn(T)>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self { queue: self.queue.clone(), ..*self }
    }
}

impl<T: Send + 'static> Sender<T> {
    /// Sends a message. It is dropped if the receiver is no longer part of the interface.
    pub fn send(&self, value: T) {
        self.queue.messages.lock().unwrap().push((self.receiver, Box::new(value)));
        self.queue.wake();
    }
}

const MAX_THREADS: usize = 8;
const PATIENCE: Duration = Duration::from_secs(5);

type Job = (Weak<()>, Box<dyn FnOnce() + Send>);

struct Pool {
    state: Mutex<PoolState>,
    added: Condvar,
}

struct PoolState {
    jobs: Vec<Job>,
    threads: usize,
    idle: usize,
}

static POOL: Pool = Pool {
    state: Mutex::new(PoolState { jobs: Vec::new(), threads: 0, idle: 0 }),
    added: Condvar::new(),
};

pub(crate) fn run_elsewhere(wanted: Weak<()>, job: impl FnOnce() + Send + 'static) {
    let mut state = POOL.state.lock().unwrap();
    state.jobs.push((wanted, Box::new(job)));
    if state.idle < state.jobs.len() && state.threads < MAX_THREADS {
        let thread = std::thread::Builder::new().name("background".to_owned());
        match thread.spawn(|| POOL.work()) {
            Ok(_) => state.threads += 1,
            Err(_) if state.threads > 0 => {}
            Err(error) => panic!("cannot start a thread: {error}"),
        }
    }
    POOL.added.notify_one();
}

impl Pool {
    fn work(&self) {
        let mut state = self.state.lock().unwrap();
        loop {
            if let Some((wanted, job)) = state.jobs.pop() {
                drop(state);
                if wanted.strong_count() > 0 {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                }
                state = self.state.lock().unwrap();
                continue;
            }
            state.idle += 1;
            let waited = self.added.wait_timeout(state, PATIENCE);
            let (after, time) = waited.unwrap_or_else(PoisonError::into_inner);
            state = after;
            state.idle -= 1;
            if time.timed_out() && state.jobs.is_empty() {
                state.threads -= 1;
                return;
            }
        }
    }
}

thread_local! {
    static TIMERS: RefCell<Vec<(f64, Waker)>> = const { RefCell::new(Vec::new()) };
}

/// Waits for a number of seconds in a task of [`Ui::launch`](crate::Ui::launch).
///
/// The time is that of the frames, so in a test it passes with the clock of the test.
pub fn sleep(seconds: f64) -> Sleep {
    Sleep { deadline: frame_time() + seconds }
}

/// The future returned by [`sleep`].
pub struct Sleep {
    deadline: f64,
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if frame_time() >= self.deadline {
            return Poll::Ready(());
        }
        TIMERS.with(|timers| timers.borrow_mut().push((self.deadline, cx.waker().clone())));
        Poll::Pending
    }
}

pub(crate) fn fire_timers(now: f64) {
    let due: Vec<_> =
        TIMERS.with(|timers| timers.borrow_mut().extract_if(.., |(t, _)| *t <= now).collect());
    due.into_iter().for_each(|(_, waker)| waker.wake());
}

pub(crate) fn next_timer() -> Option<f64> {
    TIMERS.with(|timers| timers.borrow().iter().map(|(t, _)| *t).min_by(f64::total_cmp))
}
