//! Bounded observation policy, without opening any input node.
use razinux_platform::input_capture::InputObservation;

#[test]
fn observation_preserves_interval_and_sorted_linux_namespace_without_inventing_edges() {
    let value = InputObservation {
        before_us: 10166,
        after_us: 10169,
        codes: vec![28, 30, 96, 272, 767],
    };
    value.validate().unwrap();
    assert_eq!(value.codes, [28, 30, 96, 272, 767]);
    assert_eq!((value.before_us, value.after_us), (10166, 10169));
    InputObservation {
        before_us: 0,
        after_us: 0,
        codes: vec![],
    }
    .validate()
    .unwrap();
    InputObservation {
        before_us: u64::MAX,
        after_us: u64::MAX,
        codes: (1..=0x2ff).collect(),
    }
    .validate()
    .unwrap();
}

#[test]
fn observation_rejects_reversed_interval_reserved_unordered_or_duplicate_keys() {
    for (before_us, after_us, codes) in [
        (11, 10, vec![]),
        (10, 11, vec![0]),
        (10, 11, vec![768]),
        (10, 11, vec![30, 28]),
        (10, 11, vec![30, 30]),
        (10, 11, vec![30; 768]),
    ] {
        assert!(
            InputObservation {
                before_us,
                after_us,
                codes
            }
            .validate()
            .is_err()
        );
    }
}
