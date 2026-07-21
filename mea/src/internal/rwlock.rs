
use std::sync::PoisonError;

pub(crate) struct RwLock<T: ?Sized>(std::sync::RwLock<T>);

impl<T> RwLock<T> {
    pub(crate) const fn new(t: T) -> Self {
        Self(std::sync::RwLock::new(t))
    }
}

impl<T: ?Sized> RwLock<T> {
    pub(crate) fn read(&self) -> std::sync::RwLockReadGuard<'_, T> { panic!("STUB: not implemented") }

    pub(crate) fn write(&self) -> std::sync::RwLockWriteGuard<'_, T> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::internal::RwLock;

    #[test]
    fn test_poison_rwlock() {
        let rwlock = Arc::new(RwLock::new(42));
        let r = rwlock.clone();
        let handle = std::thread::spawn(move || {
            let _guard = r.write();
            panic!("poison");
        });
        let _ = handle.join();
        assert_eq!(*rwlock.read(), 42);
        assert_eq!(*rwlock.write(), 42);
    }
}
