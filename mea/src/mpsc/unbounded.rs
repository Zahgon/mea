
use std::fmt;
use std::future::poll_fn;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

use crate::atomicbox::AtomicOptionBox;
use crate::mpsc::RecvError;
use crate::mpsc::SendError;
use crate::mpsc::TryRecvError;

pub fn unbounded<T>() -> (UnboundedSender<T>, UnboundedReceiver<T>) { panic!("STUB: not implemented") }

struct UnboundedState {
    senders: AtomicUsize,
    rx_task: AtomicOptionBox<Waker>,
}

pub struct UnboundedSender<T> {
    state: Arc<UnboundedState>,
    sender: Option<std::sync::mpsc::Sender<T>>,
}

impl<T> Clone for UnboundedSender<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for UnboundedSender<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> Drop for UnboundedSender<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> UnboundedSender<T> {
    
    pub fn send(&self, value: T) -> Result<(), SendError<T>> { panic!("STUB: not implemented") }
}

pub struct UnboundedReceiver<T> {
    state: Arc<UnboundedState>,
    receiver: std::sync::mpsc::Receiver<T>,
}

unsafe impl<T: Send> Sync for UnboundedReceiver<T> {}

impl<T> fmt::Debug for UnboundedReceiver<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> UnboundedReceiver<T> {
    
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> { panic!("STUB: not implemented") }

    pub async fn recv(&mut self) -> Result<T, RecvError> { panic!("STUB: not implemented") }

    fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<Result<T, RecvError>> { panic!("STUB: not implemented") }
}
