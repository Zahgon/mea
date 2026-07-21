
use std::cell::UnsafeCell;
use std::convert::Infallible;
use std::fmt;
use std::mem::MaybeUninit;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use crate::semaphore::Semaphore;
use crate::semaphore::SemaphorePermit;

#[cfg(test)]
mod tests;

pub struct OnceCell<T> {
    value_set: AtomicBool,
    value: UnsafeCell<MaybeUninit<T>>,
    semaphore: Semaphore,
}

unsafe impl<T: Sync + Send> Sync for OnceCell<T> {}

unsafe impl<T: Send> Send for OnceCell<T> {}

impl<T> Default for OnceCell<T> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl<T> OnceCell<T> {
    
    pub const fn new() -> Self {
        Self {
            value_set: AtomicBool::new(false),
            value: UnsafeCell::new(MaybeUninit::uninit()),
            semaphore: Semaphore::new(1),
        }
    }

    pub const fn from_value(value: T) -> Self {
        Self {
            value_set: AtomicBool::new(true),
            value: UnsafeCell::new(MaybeUninit::new(value)),
            semaphore: Semaphore::new(1),
        }
    }

    fn initialized(&self) -> bool { panic!("STUB: not implemented") }

    fn initialized_mut(&mut self) -> bool { panic!("STUB: not implemented") }

    pub fn get(&self) -> Option<&T> { panic!("STUB: not implemented") }

    pub fn get_mut(&mut self) -> Option<&mut T> { panic!("STUB: not implemented") }

    pub async fn get_or_init<F>(&self, init: F) -> &T
    where
        F: AsyncFnOnce() -> T,
    { panic!("STUB: not implemented") }

    pub async fn get_or_try_init<E, F>(&self, init: F) -> Result<&T, E>
    where
        F: AsyncFnOnce() -> Result<T, E>,
    { panic!("STUB: not implemented") }

    pub async fn get_mut_or_init<F>(&mut self, init: F) -> &mut T
    where
        F: AsyncFnOnce() -> T,
    { panic!("STUB: not implemented") }

    pub async fn get_mut_or_try_init<E, F>(&mut self, init: F) -> Result<&mut T, E>
    where
        F: AsyncFnOnce() -> Result<T, E>,
    { panic!("STUB: not implemented") }

    pub async fn try_insert(&self, value: T) -> Result<&T, (&T, T)> { panic!("STUB: not implemented") }

    pub async fn set(&self, value: T) -> Result<(), T> { panic!("STUB: not implemented") }

    pub fn into_inner(mut self) -> Option<T> { panic!("STUB: not implemented") }

    pub fn take(&mut self) -> Option<T> { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn get_unchecked(&self) -> &T { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn get_unchecked_mut(&mut self) -> &mut T { panic!("STUB: not implemented") }

    fn set_value(&self, value: T, permit: SemaphorePermit<'_>) -> &T { panic!("STUB: not implemented") }

    fn set_value_mut(&mut self, value: T) -> &mut T { panic!("STUB: not implemented") }
}

impl<T> Drop for OnceCell<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug> fmt::Debug for OnceCell<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: Clone> Clone for OnceCell<T> {
    fn clone(&self) -> OnceCell<T> { panic!("STUB: not implemented") }
}

impl<T> From<T> for OnceCell<T> {
    fn from(value: T) -> Self { panic!("STUB: not implemented") }
}

impl<T: PartialEq> PartialEq for OnceCell<T> {
    fn eq(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}

impl<T: Eq> Eq for OnceCell<T> {}
