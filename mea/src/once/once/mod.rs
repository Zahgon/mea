
use std::fmt;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

use crate::internal::CountdownState;
use crate::semaphore::Semaphore;

#[cfg(test)]
mod tests;

pub struct Once {
    done: CountdownState,
    semaphore: Semaphore,
}

impl Default for Once {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl fmt::Debug for Once {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Once {
    
    pub const fn new() -> Self {
        Self {
            done: CountdownState::new(1),
            semaphore: Semaphore::new(1),
        }
    }

    pub fn is_completed(&self) -> bool { panic!("STUB: not implemented") }

    pub async fn call_once<F>(&self, f: F)
    where
        F: AsyncFnOnce(),
    { panic!("STUB: not implemented") }

    pub async fn wait(&self) { panic!("STUB: not implemented") }
}

struct OnceWait<'a> {
    idx: Option<usize>,
    once: &'a Once,
}

impl fmt::Debug for OnceWait<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Future for OnceWait<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}
