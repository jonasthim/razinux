use crate::inventory::{Frozen, Reader};
use razinux_core::{ProfileId, ipc::*};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
const MAX_READERS: usize = 2;
#[derive(Clone)]
pub(super) struct Access {
    pub reader: Reader,
    readers: Arc<AtomicUsize>,
}
impl Access {
    pub fn new(reader: Reader) -> Self {
        Self {
            reader,
            readers: Arc::new(AtomicUsize::new(0)),
        }
    }
}
struct Lease(Arc<AtomicUsize>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
struct Read {
    id: ProfileId,
    view: Frozen,
    offset: usize,
    started: Instant,
    _lease: Lease,
}
pub(super) struct Session {
    access: Access,
    read: Option<Read>,
    expired: bool,
}
impl Session {
    pub fn new(access: Access) -> Self {
        Self {
            access,
            read: None,
            expired: false,
        }
    }
    pub fn expire(&mut self, now: Instant) {
        if self
            .read
            .as_ref()
            .is_some_and(|r| now.saturating_duration_since(r.started) >= Duration::from_secs(15))
        {
            self.read = None;
            self.expired = true;
        }
    }
    fn error(&mut self, code: ErrorCode, message: &str) -> ResponseBody {
        self.read = None;
        ResponseBody::Error {
            code,
            message: message.into(),
        }
    }
    pub fn handle(&mut self, operation: RequestBody, now: Instant) -> ResponseBody {
        self.expire(now);
        match operation {
            RequestBody::InventoryBeginRead {} => {
                if self.read.is_some() {
                    return self.error(
                        ErrorCode::InvalidRequest,
                        "Finish the active inventory read first",
                    );
                }
                self.expired = false;
                let view = self.access.reader.freeze();
                if view.status.validate().is_err() {
                    return self.error(
                        ErrorCode::Unavailable,
                        "Invalid inventory observation status",
                    );
                }
                let id = ProfileId::new_v4();
                let status = view.status.clone();
                if !view.endpoints.is_empty() {
                    if self
                        .access
                        .readers
                        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                            (n < MAX_READERS).then_some(n + 1)
                        })
                        .is_err()
                    {
                        return self.error(ErrorCode::Busy, "Inventory reader capacity reached");
                    }
                    self.read = Some(Read {
                        id,
                        view,
                        offset: 0,
                        started: now,
                        _lease: Lease(self.access.readers.clone()),
                    });
                }
                ResponseBody::InventoryReadStarted {
                    transfer: id,
                    status,
                }
            }
            RequestBody::InventoryRead { transfer, offset } => {
                let Some(read) = self.read.as_mut() else {
                    return self.error(
                        if self.expired {
                            ErrorCode::Expired
                        } else {
                            ErrorCode::InvalidRequest
                        },
                        "No active inventory snapshot; start a new read",
                    );
                };
                if read.id != transfer || read.offset != offset as usize {
                    return self.error(
                        ErrorCode::InvalidRequest,
                        "Invalid inventory snapshot identity or offset",
                    );
                }
                let Some(entry) = read.view.endpoints.get(read.offset).cloned() else {
                    return self.error(
                        ErrorCode::InvalidRequest,
                        "Inventory read exceeded snapshot",
                    );
                };
                read.offset += 1;
                let finished = read.offset == read.view.endpoints.len();
                if finished {
                    self.read = None;
                }
                ResponseBody::InventoryEntry {
                    transfer,
                    offset,
                    entry,
                }
            }
            RequestBody::InventoryRefresh {} => match self.access.reader.refresh() {
                Ok(()) => ResponseBody::InventoryRefreshQueued {},
                Err(_) => self.error(
                    ErrorCode::Unavailable,
                    "Inventory discovery is disabled or stopped",
                ),
            },
            _ => self.error(ErrorCode::InvalidRequest, "Unexpected inventory operation"),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::Monitor;
    use razinux_core::inventory::{HidEndpoint, HidTransport, InventoryPhase};
    use std::{sync::atomic::AtomicBool, thread};
    #[test]
    fn an_absolute_read_expiry_releases_capacity_without_discarding_observations() {
        let monitor = Monitor::start(
            |_: &AtomicBool| {
                Ok(vec![HidEndpoint {
                    association: razinux_core::inventory::HidAssociation::Unresolved,
                    path: b"/dev/fixture".to_vec(),
                    vendor_id: 0x1532,
                    product_id: 0xffff,
                    interface: -1,
                    transport: HidTransport::Unknown,
                    product: None,
                }])
            },
            Duration::from_secs(60),
        )
        .unwrap();
        let reader = monitor.reader();
        let until = Instant::now() + Duration::from_secs(3);
        while reader.snapshot().status.phase != InventoryPhase::Ready {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
        let access = Access::new(reader.clone());
        let mut session = Session::new(access.clone());
        let now = Instant::now();
        let id = match session.handle(RequestBody::InventoryBeginRead {}, now) {
            ResponseBody::InventoryReadStarted { transfer, .. } => transfer,
            _ => panic!("header"),
        };
        assert_eq!(access.readers.load(Ordering::Acquire), 1);
        session.expire(now + Duration::from_secs(16));
        assert_eq!(access.readers.load(Ordering::Acquire), 0);
        assert!(matches!(
            session.handle(
                RequestBody::InventoryRead {
                    transfer: id,
                    offset: 0
                },
                now + Duration::from_secs(16)
            ),
            ResponseBody::Error {
                code: ErrorCode::Expired,
                ..
            }
        ));
        assert_eq!(reader.snapshot().endpoints.len(), 1);
    }
}
