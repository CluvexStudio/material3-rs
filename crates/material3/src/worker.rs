use std::thread::{Builder, JoinHandle};

pub struct Worker<T>(Option<JoinHandle<T>>);

impl<T: Send + 'static> Worker<T> {
    pub fn start(name: &str, work: impl FnOnce() -> T + Send + 'static) -> Self {
        Self(Builder::new().name(name.into()).spawn(work).ok())
    }
}

impl<T> Worker<T> {
    pub fn finish(mut self) -> Option<T> {
        self.0.take()?.join().ok()
    }
}

impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.0.take().map(JoinHandle::join);
    }
}
