
use std::any::type_name;
use std::cell::UnsafeCell;
use std::fmt;
use std::future::Future;
use std::future::IntoFuture;
use std::hint;
use std::mem;
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::ptr;
use std::ptr::NonNull;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering;
use std::sync::atomic::fence;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

#[cfg(test)]
mod tests;

pub fn channel<T>() -> (Sender<T>, Receiver<T>) { panic!("STUB: not implemented") }

pub struct Sender<T> {
    channel_ptr: NonNull<Channel<T>>,
}

impl<T> fmt::Debug for Sender<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for Sender<T> {}
unsafe impl<T: Sync> Sync for Sender<T> {}

#[inline(always)]
fn sender_wake_up_receiver<T>(channel: &Channel<T>, state: u8) { panic!("STUB: not implemented") }

impl<T> Sender<T> {
    
    pub fn send(self, message: T) -> Result<(), SendError<T>> { panic!("STUB: not implemented") }

    pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct Receiver<T> {
    channel_ptr: NonNull<Channel<T>>,
}

impl<T> fmt::Debug for Receiver<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for Receiver<T> {}

impl<T> Unpin for Receiver<T> {}

impl<T> IntoFuture for Receiver<T> {
    type Output = Result<T, RecvError>;

    type IntoFuture = Recv<T>;

    fn into_future(self) -> Self::IntoFuture { panic!("STUB: not implemented") }
}

impl<T> Receiver<T> {
    
    pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }

    pub fn has_message(&self) -> bool { panic!("STUB: not implemented") }

    pub fn try_recv(&self) -> Result<T, TryRecvError> { panic!("STUB: not implemented") }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct Recv<T> {
    channel_ptr: NonNull<Channel<T>>,
}

impl<T> fmt::Debug for Recv<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for Recv<T> {}

fn recv_awaken<T>(channel: &Channel<T>) -> Poll<Result<T, RecvError>> { panic!("STUB: not implemented") }

impl<T> Future for Recv<T> {
    type Output = Result<T, RecvError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

impl<T> Drop for Recv<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

struct Channel<T> {
    state: AtomicU8,
    message: UnsafeCell<MaybeUninit<T>>,
    waker: UnsafeCell<MaybeUninit<Waker>>,
}

impl<T> Channel<T> {
    const fn new() -> Self {
        Self {
            state: AtomicU8::new(EMPTY),
            message: UnsafeCell::new(MaybeUninit::uninit()),
            waker: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    #[inline(always)]
    unsafe fn message(&self) -> &T { panic!("STUB: not implemented") }

    #[inline(always)]
    unsafe fn write_message(&self, message: T) { panic!("STUB: not implemented") }

    #[inline(always)]
    unsafe fn drop_message(&self) { panic!("STUB: not implemented") }

    #[inline(always)]
    unsafe fn take_message(&self) -> T { panic!("STUB: not implemented") }

    unsafe fn write_waker(&self, waker: Waker) -> Poll<Result<T, RecvError>> { panic!("STUB: not implemented") }

    #[inline(always)]
    unsafe fn drop_waker(&self) { panic!("STUB: not implemented") }

    #[inline(always)]
    unsafe fn take_waker(&self) -> Waker { panic!("STUB: not implemented") }
}

unsafe fn dealloc<T>(channel: NonNull<Channel<T>>) { panic!("STUB: not implemented") }

pub struct SendError<T> {
    channel_ptr: NonNull<Channel<T>>,
}

unsafe impl<T: Send> Send for SendError<T> {}

unsafe impl<T: Sync> Sync for SendError<T> {}

impl<T> SendError<T> {
    
    pub fn as_inner(&self) -> &T { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

impl<T> Drop for SendError<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> std::error::Error for SendError<T> {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TryRecvError {
    
    Empty,
    
    Disconnected,
}

impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for TryRecvError {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum RecvError {
    
    Disconnected,
}

impl fmt::Display for RecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for RecvError {}

const EMPTY: u8 = 0b011;

const MESSAGE: u8 = 0b100;

const RECEIVING: u8 = 0b000;

const AWAKING: u8 = 0b001;

const DISCONNECTED: u8 = 0b010;
