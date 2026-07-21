
use std::task::Context;
use std::task::Waker;

use slab::Slab;

#[derive(Debug)]
pub(crate) struct WaitSet {
    waiters: Slab<Waker>,
}

impl WaitSet {
    
    pub const fn new() -> Self {
        Self {
            waiters: Slab::new(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn wake_all(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn register_waker(&mut self, idx: &mut Option<usize>, cx: &mut Context<'_>) { panic!("STUB: not implemented") }
}
