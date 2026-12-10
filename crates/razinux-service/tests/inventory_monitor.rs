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
        association: razinux_core::inventory::HidAssociation::Unresolved,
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

fn connected(handle: razinux_core::inventory::UsbConnectionId, inode: u64) -> HidEndpoint {
    use razinux_core::inventory::{HidAssociation, UsbGeneration, UsbParent};
    let mut entry = entry();
    entry.transport = HidTransport::Usb;
    entry.association = HidAssociation::Usb {
        handle,
        parent: UsbParent {
            generation: UsbGeneration {
                sysfs_path: b"/sys/devices/pci/usb1/1-2.3.2".to_vec(),
                device: 27,
                inode,
                changed: 123,
                changed_ns: 456,
            },
            vendor_id: entry.vendor_id,
            product_id: entry.product_id,
            product: Some("USB product".into()),
        },
    };
    entry
}
#[test]
fn handles_survive_same_generation_but_not_successful_absence_or_replacement() {
    use razinux_core::inventory::UsbConnectionId;
    let incoming = UsbConnectionId::new_v4();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut monitor = Monitor::start(
        move |_| match count.fetch_add(1, Ordering::AcqRel) {
            0 => Ok(vec![connected(incoming, 1)]),
            1 => {
                let mut renamed = connected(UsbConnectionId::new_v4(), 1);
                if let razinux_core::inventory::HidAssociation::Usb { parent, .. } =
                    &mut renamed.association
                {
                    parent.product = Some("changed USB label, same generation".into());
                }
                Ok(vec![renamed])
            }
            2 => Err("temporary failure".into()),
            3 => Ok(vec![connected(UsbConnectionId::new_v4(), 1)]),
            4 => Ok(vec![]),
            5 => Ok(vec![connected(incoming, 1)]),
            _ => Ok(vec![connected(incoming, 2)]),
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let reader = monitor.reader();
    let first = wait(&reader, |v| v.status.revision == 1);
    let original = first.usb_connections().unwrap()[0].handle;
    assert!(
        reader
            .resolve_connection(UsbConnectionId::new_v4())
            .is_err()
    );
    assert_eq!(
        reader.resolve_connection(original).unwrap().endpoints,
        first.endpoints
    );
    reader.refresh().unwrap();
    let next = wait(&reader, |v| v.status.revision == 2);
    assert_eq!(next.usb_connections().unwrap()[0].handle, original);
    assert_eq!(
        next.usb_connections().unwrap()[0].parent.product.as_deref(),
        Some("changed USB label, same generation")
    );
    reader.refresh().unwrap();
    let failed = wait(&reader, |v| v.status.phase == InventoryPhase::Unavailable);
    assert_eq!(failed.endpoints, next.endpoints);
    assert!(reader.resolve_connection(original).is_err());
    reader.refresh().unwrap();
    wait(&reader, |v| v.status.revision == 3);
    assert!(reader.resolve_connection(original).is_ok());
    reader.refresh().unwrap();
    wait(&reader, |v| v.status.revision == 4);
    assert!(reader.resolve_connection(original).is_err());
    reader.refresh().unwrap();
    let returned = wait(&reader, |v| v.status.revision == 5);
    let fresh = returned.usb_connections().unwrap()[0].handle;
    assert_ne!(fresh, original);
    assert!(reader.resolve_connection(original).is_err());
    reader.refresh().unwrap();
    let replaced = wait(&reader, |v| v.status.revision == 6);
    let latest = replaced.usb_connections().unwrap()[0].handle;
    assert_ne!(latest, fresh);
    assert!(reader.resolve_connection(fresh).is_err());
    monitor.stop().unwrap();
    assert!(reader.resolve_connection(latest).is_err());
    assert!(Reader::disabled().resolve_connection(latest).is_err());
}
#[test]
fn contradictory_association_rejects_complete_refresh_and_keeps_previous_observation() {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId};
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let monitor = Monitor::start(
        move |_| {
            let first = connected(UsbConnectionId::new_v4(), 1);
            if calls.fetch_add(1, Ordering::AcqRel) == 0 {
                return Ok(vec![first]);
            }
            let mut second = first.clone();
            second.path = b"/dev/second".to_vec();
            if let HidAssociation::Usb { parent, .. } = &mut second.association {
                parent.product = Some("contradiction".into());
            }
            Ok(vec![first, second])
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let reader = monitor.reader();
    let first = wait(&reader, |v| v.status.revision == 1);
    reader.refresh().unwrap();
    let failed = wait(&reader, |v| v.status.phase == InventoryPhase::Unavailable);
    assert_eq!(failed.endpoints, first.endpoints);
    assert_eq!(failed.status.revision, 1);
}
