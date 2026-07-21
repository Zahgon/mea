
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;

use crate::internal::Mutex;
use crate::internal::RwLock;
use crate::internal::WaitSet;

#[cfg(test)]
mod tests;

pub fn channel<T: Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) { panic!("STUB: not implemented") }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecvError {
    
    Lagged(u64),
    
    Disconnected,
}

impl fmt::Display for RecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for RecvError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TryRecvError {
    
    Empty,
    
    Lagged(u64),
    
    Disconnected,
}

impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for TryRecvError {}

#[derive(Debug)]
struct Slot<T> {
    
    msg: Option<T>,
    
    version: u64,
}

struct Shared<T> {
    buffer: Box<[RwLock<Slot<T>>]>,
    capacity: usize,
    mask: usize,
    
    tail_cnt: AtomicU64,
    
    senders: AtomicUsize,
    
    waiters: Mutex<WaitSet>,
}

pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> Sender<T> {
    
    pub fn send(&self, msg: T) { panic!("STUB: not implemented") }

    pub fn subscribe(&self) -> Receiver<T> { panic!("STUB: not implemented") }
}

pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
    head: u64,
}

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T: Clone> Receiver<T> {
    
    pub async fn recv(&mut self) -> Result<T, RecvError> { panic!("STUB: not implemented") }

    pub fn try_recv(&mut self) -> Result<T, TryRecvError> { panic!("STUB: not implemented") }
}

impl<T> Receiver<T> {
    
    pub fn resubscribe(&self) -> Self { panic!("STUB: not implemented") }
}

struct Recv<'a, T> {
    receiver: &'a mut Receiver<T>,
    index: Option<usize>,
}

impl<T: Clone> Future for Recv<'_, T> {
    type Output = Result<T, RecvError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}
