#![cfg(feature = "keyboard-onboard-key-write-lab")]

use razinux_protocol::{
    keyboard25::{
        layout::KeyboardModel,
        onboard_edit::{Layer, snapshot::ObservedAssignment},
    },
    profiles25::mapping_hash::compute,
};

#[test]
fn catalogue_contains_every_observed_selector_in_order() {
    for model in [KeyboardModel::BlackWidowV4, KeyboardModel::HuntsmanV3Pro] {
        for edition in 0..=u8::MAX {
            let plan = model.slot_read(edition, 3.try_into().unwrap());
            let catalogue = model.key_catalogue(edition);
            assert_eq!(plan.is_some(), catalogue.is_some());
            if let (Some(plan), Some(catalogue)) = (plan, catalogue) {
                assert!(
                    catalogue
                        .keys
                        .iter()
                        .map(|key| key.selector)
                        .eq(plan.button_ids.iter().copied())
                );
                let a = catalogue
                    .keys
                    .iter()
                    .find(|key| key.selector == 31)
                    .unwrap();
                assert_eq!((a.input_id, a.default_usage), ("KEY_A", 4));
            }
        }
    }
    let uk = KeyboardModel::HuntsmanV3Pro.key_catalogue(7).unwrap();
    assert_eq!(uk.keys.len(), 103);
    assert!(!uk.has_verified_mapping());
    assert!(uk.assignment_mapping().is_none());
}

#[test]
fn stock_catalogue_reproduces_the_reference_slot_hashes_for_every_template() {
    for (model, expected, alternate_count) in [
        (KeyboardModel::BlackWidowV4, [b"4884a8", b"4a97c2"], 120),
        (KeyboardModel::HuntsmanV3Pro, [b"47d93b", b"c769e8"], 111),
    ] {
        let plan = model.slot_read(1, 3.try_into().unwrap()).unwrap();
        let data = model
            .key_catalogue(1)
            .unwrap()
            .assignment_mapping()
            .unwrap();
        assert_eq!(data.normal_keys.len(), 126);
        assert_eq!(data.hypershift_keys.len(), alternate_count);
        let usages: Vec<_> = data.normal_keys.keys().copied().collect();
        for (pass, expected_hash) in expected.into_iter().enumerate() {
            let mut rows = Vec::new();
            for (layer, ignored) in [
                (Layer::Normal, plan.ignored_normal),
                (Layer::Hypershift, plan.ignored_hypershift),
            ] {
                let active: Vec<_> = plan
                    .button_ids
                    .iter()
                    .copied()
                    .filter(|id| !ignored.contains(id))
                    .collect();
                for (index, key_id) in active.iter().copied().enumerate() {
                    let usage = usages
                        .get(pass * active.len() + index)
                        .copied()
                        .unwrap_or(4);
                    rows.push(ObservedAssignment {
                        layer,
                        key_id,
                        function_id: 2,
                        reported_size: 2,
                        data: [0, usage, 0, 0, 0],
                    });
                }
            }
            let mapping = data.mapping_json(plan.button_ids, &rows).unwrap();
            assert_eq!(
                &compute(plan.button_ids, &mapping).unwrap(),
                expected_hash,
                "{model:?}"
            );
        }
    }
}
