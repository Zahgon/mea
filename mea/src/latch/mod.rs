
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;

use crate::internal::CountdownState;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Latch {
    state: CountdownState,
}

impl Latch {
    
    pub fn new(count: u32) -> Self { panic!("STUB: not implemented") }

    pub fn count(&self) -> u32 { panic!("STUB: not implemented") }

    pub fn count_down(&self) { panic!("STUB: not implemented") }

    pub fn arrive(&self, n: u32) { panic!("STUB: not implemented") }

    pub fn try_wait(&self) -> Result<(), u32> { panic!("STUB: not implemented") }

    pub async fn wait(&self) { panic!("STUB: not implemented") }

    pub async fn wait_owned(self: Arc<Self>) { panic!("STUB: not implemented") }
}

impl Latch {
    fn intern_poll(&self, idx: &mut Option<usize>, cx: &mut Context<'_>) -> Poll<()> { panic!("STUB: not implemented") }
}

#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct LatchWait<'a> {
    idx: Option<usize>,
    latch: &'a Latch,
}

impl fmt::Debug for LatchWait<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Future for LatchWait<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct OwnedLatchWait {
    idx: Option<usize>,
    latch: Arc<Latch>,
}

impl fmt::Debug for OwnedLatchWait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Future for OwnedLatchWait {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}
