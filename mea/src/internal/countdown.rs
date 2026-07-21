
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;
use std::task::Context;

use crate::internal::Mutex;
use crate::internal::WaitSet;

#[derive(Debug)]
pub(crate) struct CountdownState {
    state: AtomicU32,
    waiters: Mutex<WaitSet>,
}

impl CountdownState {
    pub(crate) const fn new(count: u32) -> Self {
        Self {
            state: AtomicU32::new(count),
            waiters: Mutex::new(WaitSet::new()),
        }
    }

    pub(crate) fn state(&self) -> u32 { panic!("STUB: not implemented") }

    pub(crate) fn cas_state(&self, current: u32, new: u32) -> Result<(), u32> { panic!("STUB: not implemented") }

    pub(crate) fn wake_all(&self) { panic!("STUB: not implemented") }

    pub(crate) fn register_waker(&self, idx: &mut Option<usize>, cx: &mut Context<'_>) { panic!("STUB: not implemented") }

    pub(crate) fn spin_wait(&self, n: usize) -> Result<(), u32> { panic!("STUB: not implemented") }

    pub(crate) fn decrement(&self, n: u32) -> bool { panic!("STUB: not implemented") }
}
