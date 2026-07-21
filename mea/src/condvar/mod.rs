
use std::fmt;
use std::task::Waker;

use crate::internal;
use crate::mutex;
use crate::mutex::MutexGuard;
use crate::mutex::OwnedMutexGuard;

#[cfg(test)]
mod tests;

pub struct Condvar {
    s: internal::Semaphore,
}

impl fmt::Debug for Condvar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Default for Condvar {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl Condvar {
    
    pub const fn new() -> Condvar {
        Condvar {
            s: internal::Semaphore::new(0),
        }
    }

    pub fn notify_one(&self) { panic!("STUB: not implemented") }

    pub fn notify_all(&self) { panic!("STUB: not implemented") }

    pub async fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> { panic!("STUB: not implemented") }

    pub async fn wait_owned<T>(&self, guard: OwnedMutexGuard<T>) -> OwnedMutexGuard<T> { panic!("STUB: not implemented") }

    pub async fn wait_while<'a, T, F>(
        &self,
        mut guard: MutexGuard<'a, T>,
        mut condition: F,
    ) -> MutexGuard<'a, T>
    where
        F: FnMut(&mut T) -> bool,
    { panic!("STUB: not implemented") }

    pub async fn wait_while_owned<T, F>(
        &self,
        mut guard: OwnedMutexGuard<T>,
        mut condition: F,
    ) -> OwnedMutexGuard<T>
    where
        F: FnMut(&mut T) -> bool,
    { panic!("STUB: not implemented") }
}
