
use std::fmt;
use std::future::Future;
use std::future::IntoFuture;
use std::pin::Pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;

use crate::internal::CountdownState;

#[cfg(test)]
mod tests;

pub struct WaitGroup {
    state: Arc<CountdownState>,
}

impl fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Default for WaitGroup {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl WaitGroup {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }
}

impl Clone for WaitGroup {
    
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl Drop for WaitGroup {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl IntoFuture for WaitGroup {
    type Output = ();
    type IntoFuture = Wait;

    fn into_future(self) -> Self::IntoFuture { panic!("STUB: not implemented") }
}

#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct Wait {
    idx: Option<usize>,
    state: Arc<CountdownState>,
}

impl Clone for Wait {
    
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl fmt::Debug for Wait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Future for Wait {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}
