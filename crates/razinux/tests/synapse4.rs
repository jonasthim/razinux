use razinux_core::synapse4::{Record, Rejection, Synapse4File};
use serde_json::Value;
use std::{path::Path, process::Command};

const FIXTURE: &str = "fixtures/naga-profile-reference.synapse4";

#[test]
fn cli_inspects_the_pinned_writer_fixture_and_keeps_both_checksum_styles() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(FIXTURE);
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("inspect-synapse4")
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["product_id"], 143);
    assert_eq!(value["profiles"][0]["checksum"], "sorted_json");
    assert_eq!(value["profiles"][0]["name"], "Lab Ångström");
    assert_eq!(value["profiles"][0]["payload"]["gamemode"], 1);
    assert_eq!(value["profiles"][1]["checksum"], "escaped_less_than");
    assert_eq!(value["profiles"][1]["name"], "Lab <Ångström");
    let macros = value["macros"].as_array().unwrap();
    assert_eq!(macros.len(), 2);
    assert_eq!(macros[0], macros[1]);
    assert_eq!(macros[0]["payload"]["guid"], "macro-id");
}

#[test]
fn one_bad_record_does_not_hide_the_rest_of_the_file() {
    let mut envelope: Value =
        serde_json::from_str(include_str!("fixtures/naga-profile-reference.synapse4")).unwrap();
    envelope["profiles"][0]["payload"] = envelope["profiles"][1]["payload"].clone();
    envelope["macros"][0] = Value::Null;
    let parsed = Synapse4File::from_bytes(&serde_json::to_vec(&envelope).unwrap()).unwrap();
    assert!(matches!(
        &parsed.profiles[..],
        [
            Record::Rejected {
                reason: Rejection::ChecksumMismatch,
                ..
            },
            Record::Decoded { .. }
        ]
    ));
    assert!(matches!(
        &parsed.macros[..],
        [
            Record::Rejected {
                reason: Rejection::InvalidFields,
                ..
            },
            Record::Decoded { .. }
        ]
    ));
}
