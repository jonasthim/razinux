use razinux_core::inventory::{HidEndpoint, HidTransport};
use razinux_service::inventory_codec::{MAX_DOCUMENT, decode_inventory, encode_inventory};
#[test]
fn a_valid_large_inventory_round_trips_without_frame_size_truncation() {
    let entries = (0..300)
        .map(|i| HidEndpoint {
            path: format!("/dev/hidraw{i}").into_bytes(),
            vendor_id: 0x1532,
            product_id: 0xffff,
            interface: -1,
            transport: HidTransport::Unknown,
            product: Some("x".repeat(256)),
        })
        .collect::<Vec<_>>();
    let bytes = encode_inventory(&entries).unwrap();
    assert!(bytes.len() > 65536);
    assert_eq!(decode_inventory(&bytes).unwrap(), entries);
}
#[test]
fn inventory_codec_refuses_invalid_duplicate_unknown_or_truncated_documents() {
    for bytes in [
        br#"{"format":"other","version":1,"endpoints":[]}"#.as_slice(),
        br#"{"format":"razinux.hid-inventory","version":99,"endpoints":[]}"#.as_slice(),
        br#"{"format":"razinux.hid-inventory","version":1,"endpoints":[],"extra":true}"#.as_slice(),
        br#"{"format":"razinux.hid-inventory","version":1,"version":1,"endpoints":[]}"#.as_slice(),
    ] {
        assert!(decode_inventory(bytes).is_err());
    }
    let bytes = encode_inventory(&[]).unwrap();
    assert!(decode_inventory(&bytes[..bytes.len() - 1]).is_err());
    assert!(decode_inventory(&vec![b' '; MAX_DOCUMENT + 1]).is_err());
}
#[test]
fn a_schema_valid_inventory_that_exceeds_the_document_bound_is_refused() {
    let entries = (0..1024)
        .map(|i| {
            let mut path = vec![255; 4096];
            path[0] = b'/';
            path[4092..].copy_from_slice(format!("{i:04x}").as_bytes());
            HidEndpoint {
                path,
                vendor_id: 0x1532,
                product_id: 0xffff,
                interface: -1,
                transport: HidTransport::Unknown,
                product: Some("\x01".repeat(256)),
            }
        })
        .collect::<Vec<_>>();
    razinux_core::inventory::validate_endpoints(&entries).unwrap();
    assert!(encode_inventory(&entries).is_err());
}
