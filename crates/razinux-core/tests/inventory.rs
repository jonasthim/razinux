use razinux_core::inventory::{HidEndpoint, HidTransport, MAX_ENDPOINTS, validate_endpoints};
fn endpoint(path: Vec<u8>) -> HidEndpoint {
    HidEndpoint {
        path,
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: -1,
        transport: HidTransport::Unknown,
        product: None,
    }
}
#[test]
fn inventory_admits_unknown_razer_models_and_transports_without_assuming_support() {
    for transport in [
        HidTransport::Usb,
        HidTransport::Bluetooth,
        HidTransport::I2c,
        HidTransport::Spi,
        HidTransport::Unknown,
    ] {
        let mut entry = endpoint(b"/dev/hidraw9".to_vec());
        entry.transport = transport;
        validate_endpoints(&[entry]).unwrap();
    }
    validate_endpoints(&[]).unwrap();
}
#[test]
fn inventory_rejects_foreign_duplicate_or_unbounded_endpoint_metadata() {
    let good = endpoint(b"/dev/hidraw9".to_vec());
    assert!(validate_endpoints(&[good.clone(), good.clone()]).is_err());
    let mut foreign = good.clone();
    foreign.vendor_id = 0x046d;
    assert!(validate_endpoints(&[foreign]).is_err());
    for path in [
        vec![],
        b"relative".to_vec(),
        b"/dev/hi\0draw".to_vec(),
        vec![b'/'; 4097],
    ] {
        assert!(validate_endpoints(&[endpoint(path)]).is_err());
    }
    let mut named = good.clone();
    named.product = Some("x".repeat(257));
    assert!(validate_endpoints(&[named]).is_err());
    assert!(validate_endpoints(&vec![good; MAX_ENDPOINTS + 1]).is_err());
}
#[test]
fn observation_status_distinguishes_empty_success_from_missing_or_failed_discovery() {
    use razinux_core::inventory::{InventoryPhase, InventoryStatus};
    InventoryStatus::disabled().validate().unwrap();
    let ready = InventoryStatus {
        phase: InventoryPhase::Ready,
        revision: 1,
        endpoints: 0,
        observed_ago_ms: Some(0),
        refreshing: false,
        error: None,
    };
    ready.validate().unwrap();
    let mut bad = ready.clone();
    bad.revision = 0;
    assert!(bad.validate().is_err());
    let mut failed = ready;
    failed.phase = InventoryPhase::Unavailable;
    assert!(failed.validate().is_err());
    failed.error = Some("metadata failed".into());
    failed.validate().unwrap();
    failed.error = Some("x".repeat(1025));
    assert!(failed.validate().is_err());
}
