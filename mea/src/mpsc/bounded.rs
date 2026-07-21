
use std::fmt;
use std::future::Future;
use std::future::poll_fn;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

use crate::atomicbox::AtomicOptionBox;
use crate::internal::Acquire;
use crate::internal::Semaphore;
use crate::mpsc::RecvError;
use crate::mpsc::SendError;
use crate::mpsc::TryRecvError;
use crate::mpsc::error::TrySendError;

#[track_caller]
pub fn bounded<T>(buffer: usize) -> (BoundedSender<T>, BoundedReceiver<T>) { panic!("STUB: not implemented") }

struct BoundedState {
    senders: AtomicUsize,
    tx_permits: Semaphore,
    rx_task: AtomicOptionBox<Waker>,
}

pub struct BoundedSender<T> {
    state: Arc<BoundedState>,
    sender: Option<std::sync::mpsc::SyncSender<T>>,
}

impl<T> Clone for BoundedSender<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for BoundedSender<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> Drop for BoundedSender<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> BoundedSender<T> {
    
    pub async fn send(&self, value: T) -> Result<(), SendError<T>> { panic!("STUB: not implemented") }

    pub fn try_send(&self, value: T) -> Result<(), TrySendError<T>> { panic!("STUB: not implemented") }
}

pub struct BoundedReceiver<T> {
    state: Arc<BoundedState>,
    receiver: Option<std::sync::mpsc::Receiver<T>>,
}

unsafe impl<T: Send> Sync for BoundedReceiver<T> {}

impl<T> fmt::Debug for BoundedReceiver<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> Drop for BoundedReceiver<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> BoundedReceiver<T> {
    
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> { panic!("STUB: not implemented") }

    pub async fn recv(&mut self) -> Result<T, RecvError> { panic!("STUB: not implemented") }

    fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<Result<T, RecvError>> { panic!("STUB: not implemented") }
}
