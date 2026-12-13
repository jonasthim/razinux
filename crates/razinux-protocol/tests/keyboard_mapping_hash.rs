#![cfg(feature = "profile-mapping-hash-write-lab")]

use razinux_protocol::profiles25::mapping_hash::{MappingHashError, compute, normalized_json};
use serde::Deserialize;

#[derive(Deserialize)]
struct MappingCapture {
    name: String,
    button_ids: Vec<u8>,
    button_assignments_json: String,
    normalized_json: Option<String>,
    hash: [u8; 6],
}

#[test]
fn matches_the_exact_projection_and_hash_from_both_keyboard_engines() {
    let captures: Vec<MappingCapture> =
        serde_json::from_str(include_str!("fixtures/keyboard-mapping-hashes.json")).unwrap();
    assert_eq!(captures.len(), 7);
    for capture in captures {
        assert_eq!(
            normalized_json(&capture.button_ids, &capture.button_assignments_json).unwrap(),
            capture.normalized_json,
            "{}",
            capture.name
        );
        assert_eq!(
            compute(&capture.button_ids, &capture.button_assignments_json).unwrap(),
            capture.hash,
            "{}",
            capture.name
        );
    }
}

#[test]
fn rejects_an_assignment_without_a_representable_input_identifier() {
    let bad = r#"{"31":{"NormalMode":{"mapping":{"outputType":"keyboardGroup"}}}}"#;
    assert!(matches!(
        compute(&[31], bad),
        Err(MappingHashError::InvalidMapping {
            button: 31,
            layer: "NormalMode"
        })
    ));
}
