
use slab::Slab;

#[derive(Debug)]
pub(crate) struct WaitList<T> {
    
    guard: Option<usize>,
    nodes: Slab<Node<T>>,
}

#[derive(Debug)]
struct Node<T> {
    prev: usize,
    next: usize,
    stat: Option<T>,
}

impl<T> WaitList<T> {
    
    fn ensure_init(&mut self) -> usize { panic!("STUB: not implemented") }

    pub(crate) const fn new() -> Self {
        Self {
            guard: None,
            nodes: Slab::new(),
        }
    }

    pub(crate) fn register_waiter_to_head(
        &mut self,
        idx: &mut Option<usize>,
        f: impl FnOnce() -> Option<T>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn register_waiter_to_tail(
        &mut self,
        idx: &mut Option<usize>,
        f: impl FnOnce() -> Option<T>,
    ) { panic!("STUB: not implemented") }

    pub(crate) fn remove_waiter(
        &mut self,
        idx: usize,
        f: impl FnOnce(&mut T) -> bool,
    ) -> Option<&mut T> { panic!("STUB: not implemented") }

    pub(crate) fn remove_first_waiter(&mut self, f: impl FnOnce(&mut T) -> bool) -> Option<&mut T> { panic!("STUB: not implemented") }

    pub(crate) fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn with_mut(&mut self, idx: usize, drop: impl FnOnce(&mut T) -> bool) { panic!("STUB: not implemented") }
}
