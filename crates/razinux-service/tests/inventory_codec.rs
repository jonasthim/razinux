use razinux_core::inventory::{HidEndpoint, HidTransport};
use razinux_service::inventory_codec::{MAX_DOCUMENT, decode_inventory, encode_inventory};
#[test]
fn a_valid_large_inventory_round_trips_without_frame_size_truncation() {
    let entries = (0..300)
        .map(|i| HidEndpoint {
            association: razinux_core::inventory::HidAssociation::Unresolved,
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
        br#"{"format":"razinux.hid-inventory","version":2,"endpoints":[],"extra":true}"#.as_slice(),
        br#"{"format":"razinux.hid-inventory","version":2,"version":2,"endpoints":[]}"#.as_slice(),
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
                association: razinux_core::inventory::HidAssociation::Unresolved,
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

#[test]
fn document_two_requires_association_and_refuses_the_old_document_without_adapter() {
    let encoded = encode_inventory(&[]).unwrap();
    let document: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(document["version"], 2);
    assert!(
        decode_inventory(br#"{"format":"razinux.hid-inventory","version":1,"endpoints":[]}"#)
            .is_err()
    );
    assert!(decode_inventory(br#"{"format":"razinux.hid-inventory","version":2,"endpoints":[{"path":[47,120],"vendor_id":5426,"product_id":144,"interface":0,"transport":"usb","product":null}]}"#).is_err());
}
