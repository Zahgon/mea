
use std::any::type_name;
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct SendError<T>(T);

impl<T> SendError<T> {
    
    pub fn as_inner(&self) -> &T { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }

    pub(super) fn new(msg: T) -> SendError<T> { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> std::error::Error for SendError<T> {}

#[derive(Clone, PartialEq, Eq)]
pub enum TrySendError<T> {
    
    Full(T),
    
    Disconnected(T),
}

impl<T> TrySendError<T> {
    
    pub fn as_inner(&self) -> &T { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> std::error::Error for TrySendError<T> {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecvError {
    
    Disconnected,
}

impl fmt::Display for RecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for RecvError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TryRecvError {
    
    Empty,
    
    Disconnected,
}

impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl std::error::Error for TryRecvError {}
