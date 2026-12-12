//! Service-owned metadata observations. Discovery runs off IPC/UI threads.
use crate::inventory_codec::encode_inventory;
use razinux_core::inventory::{
    HidAssociation, HidEndpoint, InventoryPhase, InventoryStatus, InventoryView, UsbConnection,
    UsbConnectionId, validate_endpoints,
};
use std::{
    collections::HashMap,
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
#[derive(Clone)]
struct Cached {
    phase: InventoryPhase,
    revision: u64,
    endpoints: Arc<Vec<HidEndpoint>>,
    observed: Option<Instant>,
    refreshing: bool,
    error: Option<String>,
}
struct Inner {
    state: Mutex<Arc<Cached>>,
    requested: Mutex<bool>,
    wake: Condvar,
    cancel: AtomicBool,
    alive: AtomicBool,
    enabled: bool,
}
#[derive(Clone)]
pub struct Reader(Arc<Inner>);
pub(crate) struct Frozen {
    pub status: InventoryStatus,
    pub endpoints: Arc<Vec<HidEndpoint>>,
}
impl Frozen {
    fn into_view(self) -> InventoryView {
        InventoryView {
            status: self.status,
            endpoints: (*self.endpoints).clone(),
        }
    }

    pub(crate) fn connections(self) -> io::Result<Vec<UsbConnection>> {
        if self.status.phase != InventoryPhase::Ready {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Inventory is not currently available",
            ));
        }
        self.into_view().usb_connections().map_err(io::Error::other)
    }

    pub(crate) fn resolve_connection(self, handle: UsbConnectionId) -> io::Result<UsbConnection> {
        self.connections()?
            .into_iter()
            .find(|connection| connection.handle == handle)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "USB connection is not currently observed",
                )
            })
    }
}

impl Reader {
    /// Resolve only a current read-only observation; callers must separately
    /// validate a control-node token and baseline before any future transaction.
    pub fn resolve_connection(&self, handle: UsbConnectionId) -> io::Result<UsbConnection> {
        self.freeze().resolve_connection(handle)
    }
    pub fn disabled() -> Self {
        Self::new(false)
    }
    fn new(enabled: bool) -> Self {
        Self(Arc::new(Inner {
            state: Mutex::new(Arc::new(Cached {
                phase: if enabled {
                    InventoryPhase::Pending
                } else {
                    InventoryPhase::Disabled
                },
                revision: 0,
                endpoints: Arc::new(vec![]),
                observed: None,
                refreshing: false,
                error: None,
            })),
            requested: Mutex::new(false),
            wake: Condvar::new(),
            cancel: AtomicBool::new(false),
            alive: AtomicBool::new(enabled),
            enabled,
        }))
    }
    pub(crate) fn freeze(&self) -> Frozen {
        let cached = self
            .0
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let stopped = self.0.enabled && !self.0.alive.load(Ordering::Acquire);
        Frozen {
            status: InventoryStatus {
                phase: if stopped {
                    InventoryPhase::Unavailable
                } else {
                    cached.phase
                },
                revision: cached.revision,
                endpoints: cached.endpoints.len() as u32,
                observed_ago_ms: cached
                    .observed
                    .map(|t| t.elapsed().as_millis().min(u64::MAX as u128) as u64),
                refreshing: cached.refreshing && !stopped,
                error: if stopped {
                    Some(
                        cached
                            .error
                            .clone()
                            .unwrap_or_else(|| "Inventory monitor stopped".into()),
                    )
                } else {
                    cached.error.clone()
                },
            },
            endpoints: cached.endpoints.clone(),
        }
    }
    pub fn snapshot(&self) -> InventoryView {
        self.freeze().into_view()
    }
    pub fn refresh(&self) -> io::Result<()> {
        if !self.0.enabled {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Device inventory is disabled",
            ));
        }
        if !self.0.alive.load(Ordering::Acquire) || self.0.cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Inventory monitor is not running",
            ));
        }
        *self.0.requested.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.0.wake.notify_all();
        Ok(())
    }
    fn update(&self, apply: impl FnOnce(&mut Cached)) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = (**state).clone();
        apply(&mut next);
        *state = Arc::new(next);
    }
    fn failure(&self, message: String) {
        let message = if message.is_empty() {
            "Metadata discovery failed".into()
        } else {
            message.chars().take(1024).collect()
        };
        self.update(|s| {
            s.phase = InventoryPhase::Unavailable;
            s.refreshing = false;
            s.error = Some(message);
        });
    }
}
pub struct Monitor {
    reader: Reader,
    thread: Option<JoinHandle<()>>,
}
struct Running(Reader);
impl Drop for Running {
    fn drop(&mut self) {
        self.0.0.alive.store(false, Ordering::Release);
    }
}
impl Monitor {
    /// A provider must honour cancellation and bound its own IO. The production
    /// provider uses the isolated worker's absolute budget and cancellable pipes.
    pub fn start(
        mut discovery: impl FnMut(&AtomicBool) -> Result<Vec<HidEndpoint>, String> + Send + 'static,
        period: Duration,
    ) -> io::Result<Self> {
        if period < Duration::from_millis(50) || period > Duration::from_secs(3600) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid metadata refresh period",
            ));
        }
        let reader = Reader::new(true);
        let owner = reader.clone();
        let thread = thread::Builder::new()
            .name("razinux-inventory".into())
            .spawn(move || {
                let _running = Running(owner.clone());
                loop {
                    if owner.0.cancel.load(Ordering::Acquire) {
                        break;
                    }
                    owner.update(|s| s.refreshing = true);
                    let result = catch_unwind(AssertUnwindSafe(|| discovery(&owner.0.cancel)));
                    if owner.0.cancel.load(Ordering::Acquire) {
                        break;
                    }
                    match result {
                        Ok(result) => match result.and_then(|mut entries| {
                            validate_endpoints(&entries).map_err(|e| e.to_string())?;
                            // Worker UUIDs are scoped to that capture. Only the previous
                            // successful observation can keep a service-owned handle alive.
                            let previous = owner.freeze();
                            let mut handles = HashMap::new();
                            for entry in previous.endpoints.iter() {
                                if let HidAssociation::Usb { handle, parent } = &entry.association {
                                    handles.insert(parent.generation.clone(), *handle);
                                }
                            }
                            for entry in &mut entries {
                                if let HidAssociation::Usb { handle, parent } =
                                    &mut entry.association
                                {
                                    *handle = *handles
                                        .entry(parent.generation.clone())
                                        .or_insert_with(UsbConnectionId::new_v4);
                                }
                            }
                            encode_inventory(&entries).map_err(|e| e.to_string())?;
                            Ok(entries)
                        }) {
                            Ok(entries) => owner.update(|s| match s.revision.checked_add(1) {
                                Some(revision) => {
                                    s.phase = InventoryPhase::Ready;
                                    s.revision = revision;
                                    s.endpoints = Arc::new(entries);
                                    s.observed = Some(Instant::now());
                                    s.refreshing = false;
                                    s.error = None;
                                }
                                None => {
                                    s.phase = InventoryPhase::Unavailable;
                                    s.refreshing = false;
                                    s.error = Some("Inventory revision exhausted".into());
                                }
                            }),
                            Err(error) => owner.failure(error),
                        },
                        Err(_) => {
                            owner.failure("Inventory provider panicked".into());
                            break;
                        }
                    }
                    let requested = owner.0.requested.lock().unwrap_or_else(|e| e.into_inner());
                    let (mut requested, _) = owner
                        .0
                        .wake
                        .wait_timeout_while(requested, period, |flag| {
                            !*flag && !owner.0.cancel.load(Ordering::Acquire)
                        })
                        .unwrap_or_else(|e| e.into_inner());
                    *requested = false;
                }
                owner.update(|s| s.refreshing = false);
            })?;
        Ok(Self {
            reader,
            thread: Some(thread),
        })
    }
    pub fn reader(&self) -> Reader {
        self.reader.clone()
    }
    pub fn stop(&mut self) -> io::Result<()> {
        self.reader.0.cancel.store(true, Ordering::Release);
        // Synchronize with the wait predicate so stop cannot miss its wakeup.
        let mut requested = self
            .reader
            .0
            .requested
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *requested = true;
        self.reader.0.wake.notify_all();
        drop(requested);
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| io::Error::other("Inventory monitor stopped unexpectedly"))?;
        }
        Ok(())
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
