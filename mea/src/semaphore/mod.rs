
use std::sync::Arc;

use crate::internal;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Semaphore {
    s: internal::Semaphore,
}

impl Semaphore {
    
    pub const fn new(permits: usize) -> Self {
        Self {
            s: internal::Semaphore::new(permits),
        }
    }

    pub fn available_permits(&self) -> usize { panic!("STUB: not implemented") }

    pub fn forget(&self, n: usize) -> usize { panic!("STUB: not implemented") }

    pub fn forget_exact(&self, n: usize) { panic!("STUB: not implemented") }

    pub fn release(&self, permits: usize) { panic!("STUB: not implemented") }

    pub fn try_acquire(&self, permits: usize) -> Option<SemaphorePermit<'_>> { panic!("STUB: not implemented") }

    pub fn try_acquire_and_forget(&self, permits: usize) -> bool { panic!("STUB: not implemented") }

    pub async fn acquire(&self, permits: usize) -> SemaphorePermit<'_> { panic!("STUB: not implemented") }

    pub async fn acquire_and_forget(&self, permits: usize) { panic!("STUB: not implemented") }

    pub fn try_acquire_owned(self: Arc<Self>, permits: usize) -> Option<OwnedSemaphorePermit> { panic!("STUB: not implemented") }

    pub fn try_acquire_owned_and_forget(self: Arc<Self>, permits: usize) -> bool { panic!("STUB: not implemented") }

    pub async fn acquire_owned(self: Arc<Self>, permits: usize) -> OwnedSemaphorePermit { panic!("STUB: not implemented") }

    pub async fn acquire_owned_and_forget(self: Arc<Self>, permits: usize) { panic!("STUB: not implemented") }
}

#[must_use = "permits are released immediately when dropped"]
#[derive(Debug)]
pub struct SemaphorePermit<'a> {
    sem: &'a Semaphore,
    permits: usize,
}

impl SemaphorePermit<'_> {
    
    pub fn forget(mut self) { panic!("STUB: not implemented") }

    #[track_caller]
    pub fn merge(&mut self, mut other: Self) { panic!("STUB: not implemented") }

    pub fn split(&mut self, n: usize) -> Option<Self> { panic!("STUB: not implemented") }

    pub fn permits(&self) -> usize { panic!("STUB: not implemented") }
}

impl Drop for SemaphorePermit<'_> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

#[must_use = "permits are released immediately when dropped"]
#[derive(Debug)]
pub struct OwnedSemaphorePermit {
    sem: Arc<Semaphore>,
    permits: usize,
}

impl OwnedSemaphorePermit {
    
    pub fn forget(mut self) { panic!("STUB: not implemented") }

    #[track_caller]
    pub fn merge(&mut self, mut other: Self) { panic!("STUB: not implemented") }

    pub fn split(&mut self, n: usize) -> Option<Self> { panic!("STUB: not implemented") }

    pub fn permits(&self) -> usize { panic!("STUB: not implemented") }
}

impl Drop for OwnedSemaphorePermit {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}
