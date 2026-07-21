
use std::future::Future;
use std::pin::Pin;
use std::sync::MutexGuard;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

use crate::internal::Mutex;
use crate::internal::WaitList;

#[derive(Debug)]
pub(crate) struct Semaphore {
    
    permits: AtomicUsize,
    waiters: Mutex<WaitList<WaitNode>>,
}

#[derive(Debug)]
struct WaitNode {
    permits: usize,
    waker: Option<Waker>,
}

impl Semaphore {
    pub(crate) const fn new(permits: usize) -> Self {
        Self {
            permits: AtomicUsize::new(permits),
            waiters: Mutex::new(WaitList::new()),
        }
    }

    pub(crate) fn available_permits(&self) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn try_acquire(&self, n: usize) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn forget(&self, n: usize) -> usize { panic!("STUB: not implemented") }

    pub(crate) fn forget_exact(&self, n: usize) { panic!("STUB: not implemented") }

    pub(crate) async fn acquire(&self, n: usize) { panic!("STUB: not implemented") }

    pub(crate) fn poll_acquire(&self, n: usize) -> Acquire<'_> { panic!("STUB: not implemented") }

    pub(crate) fn release(&self, n: usize) { panic!("STUB: not implemented") }

    pub(crate) fn release_if_nonempty(&self, n: usize) { panic!("STUB: not implemented") }

    pub(crate) fn notify_all(&self) { panic!("STUB: not implemented") }

    fn insert_permits_with_lock(
        &self,
        mut rem: usize,
        waiters: MutexGuard<'_, WaitList<WaitNode>>,
    ) { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub(crate) struct Acquire<'a> {
    permits: usize,
    index: Option<usize>,
    semaphore: &'a Semaphore,
    done: bool,
}

impl Drop for Acquire<'_> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl Acquire<'_> {
    pub(crate) fn poll_once(&mut self, waker: &Waker) -> Poll<()> { panic!("STUB: not implemented") }
}

impl Future for Acquire<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

fn acquired_or_enqueue(
    sem: &Semaphore,
    needed: usize,
    idx: &mut Option<usize>,
    waker: Option<&Waker>,
    enqueue_last: bool,
) -> bool { panic!("STUB: not implemented") }
