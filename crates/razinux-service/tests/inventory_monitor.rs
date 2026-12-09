use razinux_core::inventory::{HidEndpoint, HidTransport, InventoryPhase};
use razinux_service::inventory::{Monitor, Reader};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
fn entry() -> HidEndpoint {
    HidEndpoint {
        path: b"/dev/fixture-hidraw".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: -1,
        transport: HidTransport::Unknown,
        product: None,
    }
}
fn wait(
    reader: &Reader,
    predicate: impl Fn(&razinux_core::inventory::InventoryView) -> bool,
) -> razinux_core::inventory::InventoryView {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        let view = reader.snapshot();
        if predicate(&view) {
            return view;
        }
        assert!(Instant::now() < until, "{view:?}");
        thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn refresh_failure_preserves_frozen_data_and_successful_empty_is_distinct() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let monitor = Monitor::start(
        move |_: &AtomicBool| match count.fetch_add(1, Ordering::AcqRel) {
            0 => Ok(vec![entry()]),
            1 => Err("temporary metadata failure".into()),
            _ => Ok(vec![]),
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let reader = monitor.reader();
    let first = wait(&reader, |v| v.status.phase == InventoryPhase::Ready);
    assert_eq!(first.status.revision, 1);
    assert_eq!(first.endpoints.len(), 1);
    reader.refresh().unwrap();
    let failed = wait(&reader, |v| v.status.phase == InventoryPhase::Unavailable);
    assert_eq!(failed.endpoints, first.endpoints);
    assert_eq!(failed.status.revision, 1);
    assert!(failed.status.observed_ago_ms.is_some());
    assert!(failed.status.error.is_some());
    reader.refresh().unwrap();
    let empty = wait(&reader, |v| v.status.revision == 2);
    assert_eq!(empty.status.phase, InventoryPhase::Ready);
    assert!(empty.endpoints.is_empty());
    assert!(empty.status.observed_ago_ms.is_some());
    assert_eq!(first.endpoints.len(), 1);
}
#[test]
fn disabled_and_invalid_discovery_never_invent_a_successful_empty_result() {
    let disabled = Reader::disabled();
    assert_eq!(disabled.snapshot().status.phase, InventoryPhase::Disabled);
    assert!(disabled.refresh().is_err());
    let monitor = Monitor::start(
        |_: &AtomicBool| {
            let mut bad = entry();
            bad.vendor_id = 0x046d;
            Ok(vec![bad])
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let bad = wait(&monitor.reader(), |v| {
        v.status.phase == InventoryPhase::Unavailable
    });
    assert!(bad.endpoints.is_empty());
    assert_eq!(bad.status.revision, 0);
    assert!(bad.status.observed_ago_ms.is_none());
}
#[test]
fn shutdown_cancels_and_joins_its_owned_discovery_job() {
    let entered = Arc::new(AtomicBool::new(false));
    let left = Arc::new(AtomicBool::new(false));
    let started = entered.clone();
    let ended = left.clone();
    let monitor = Monitor::start(
        move |cancel: &AtomicBool| {
            started.store(true, Ordering::Release);
            while !cancel.load(Ordering::Acquire) {
                thread::sleep(Duration::from_millis(5));
            }
            ended.store(true, Ordering::Release);
            Err("cancelled".into())
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let until = Instant::now() + Duration::from_secs(3);
    while !entered.load(Ordering::Acquire) && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(entered.load(Ordering::Acquire));
    let start = Instant::now();
    drop(monitor);
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(left.load(Ordering::Acquire));
}
#[test]
fn an_unexpected_provider_panic_is_visible_and_stops_automatic_dispatch() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let monitor = Monitor::start(
        move |_: &AtomicBool| -> Result<Vec<HidEndpoint>, String> {
            count.fetch_add(1, Ordering::AcqRel);
            panic!("fixture provider panic")
        },
        Duration::from_millis(50),
    )
    .unwrap();
    let reader = monitor.reader();
    let failed = wait(&reader, |v| v.status.phase == InventoryPhase::Unavailable);
    assert!(failed.status.error.unwrap().contains("provider"));
    thread::sleep(Duration::from_millis(80));
    assert_eq!(calls.load(Ordering::Acquire), 1);
    assert!(reader.refresh().is_err());
}
#[test]
fn refresh_requests_coalesce_while_one_discovery_job_is_running() {
    let entered = Arc::new(AtomicBool::new(false));
    let release = Arc::new(AtomicBool::new(false));
    let calls = Arc::new(AtomicUsize::new(0));
    let started = entered.clone();
    let allow = release.clone();
    let count = calls.clone();
    let monitor = Monitor::start(
        move |cancel: &AtomicBool| {
            let n = count.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                started.store(true, Ordering::Release);
                while !allow.load(Ordering::Acquire) && !cancel.load(Ordering::Acquire) {
                    thread::sleep(Duration::from_millis(5));
                }
            }
            Ok(vec![])
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let reader = monitor.reader();
    let until = Instant::now() + Duration::from_secs(3);
    while !entered.load(Ordering::Acquire) {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    for _ in 0..20 {
        reader.refresh().unwrap();
    }
    release.store(true, Ordering::Release);
    wait(&reader, |v| v.status.revision == 2);
    thread::sleep(Duration::from_millis(60));
    assert_eq!(calls.load(Ordering::Acquire), 2);
}
