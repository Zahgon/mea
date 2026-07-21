
use std::future::Future;
use std::future::IntoFuture;
use std::sync::Arc;

use crate::latch::Latch;
use crate::waitgroup::Wait;
use crate::waitgroup::WaitGroup;

#[cfg(test)]
mod tests;

pub fn new_pair() -> (ShutdownSend, ShutdownRecv) { panic!("STUB: not implemented") }

#[derive(Debug, Clone)]
pub struct ShutdownSend {
    latch: Arc<Latch>,
    wait: Wait,
}

impl ShutdownSend {
    
    pub fn shutdown(&self) { panic!("STUB: not implemented") }

    pub async fn await_shutdown(self) { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone)]
pub struct ShutdownRecv {
    latch: Arc<Latch>,
    #[allow(dead_code)] 
    wg: WaitGroup,
}

impl ShutdownRecv {
    
    pub fn watch(&self) -> ShutdownWatch { panic!("STUB: not implemented") }

    pub fn is_shutdown_now(&self) -> bool { panic!("STUB: not implemented") }

    pub async fn is_shutdown(&self) { panic!("STUB: not implemented") }

    pub fn is_shutdown_owned(&self) -> impl Future<Output = ()> + 'static {
        self.latch.clone().wait_owned()
    }
}

#[derive(Debug, Clone)]
pub struct ShutdownWatch {
    latch: Arc<Latch>,
}

impl ShutdownWatch {
    
    pub fn is_shutdown_now(&self) -> bool { panic!("STUB: not implemented") }

    pub async fn is_shutdown(&self) { panic!("STUB: not implemented") }

    pub fn is_shutdown_owned(&self) -> impl Future<Output = ()> + 'static {
        self.latch.clone().wait_owned()
    }
}
