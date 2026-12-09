use super::Retired;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::Duration,
};
pub(super) struct Alive(pub Arc<AtomicBool>);
impl Drop for Alive {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
pub(super) fn run(rx: Receiver<Retired>, _alive: Alive) {
    let mut children: Vec<Retired> = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(10)) {
            Ok(child) => children.push(child),
            Err(RecvTimeoutError::Disconnected) if children.is_empty() => break,
            Err(_) => {}
        }
        sweep(&mut children);
    }
}

pub(super) fn sweep(children: &mut Vec<Retired>) {
    let mut i = 0;
    while i < children.len() {
        match children[i].child.try_wait() {
            Ok(Some(_)) => {
                children.swap_remove(i);
            }
            // Preserve ownership and capacity after an unconfirmed wait.
            Ok(None) | Err(_) => i += 1,
        }
    }
}
