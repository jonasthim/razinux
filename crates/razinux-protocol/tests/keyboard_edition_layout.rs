#![cfg(feature = "keyboard-onboard-key-write-lab")]

use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    keyboard25::{layout::KeyboardModel, onboard_edit::snapshot::ReadStrategy},
    naga_pro::{Command, Response},
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct Product {
    product: u16,
    plans: Vec<Plan>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Plan {
    buttons: Vec<u8>,
    ignored_normal: Vec<u8>,
    ignored_hypershift: Vec<u8>,
}

#[derive(Deserialize)]
struct Case {
    raw: u8,
    plan: Option<usize>,
    request: String,
    reply: String,
}

fn frame(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn the_edition_reply_selects_the_captured_ordered_keyboard_button_list() {
    let products: Vec<Product> =
        serde_json::from_str(include_str!("fixtures/keyboard-edition-layout.json")).unwrap();
    let slot = NonZeroU8::new(3).unwrap();
    for product in products {
        let (model, strategy) = match product.product {
            647 => (KeyboardModel::BlackWidowV4, ReadStrategy::Single),
            678 => (KeyboardModel::HuntsmanV3Pro, ReadStrategy::Batch),
            _ => panic!("unexpected reference product"),
        };
        let mut encoder = Protocol25Encoder::default();
        for case in &product.cases {
            let request = Command::Edition.encode(&mut encoder).unwrap();
            assert_eq!(request.as_slice(), frame(&case.request));
            let exact = frame(&case.reply);
            let report = Command::Edition
                .decode(decode_reply(&exact, &request).unwrap())
                .unwrap();
            let Response::Edition {
                keyboard_layout,
                edition: 9,
                firmware_id: 42,
            } = report
            else {
                panic!("unexpected edition response {report:?}");
            };
            assert_eq!(keyboard_layout, case.raw);
            match (case.plan, model.slot_read(keyboard_layout, slot)) {
                (Some(index), Some(read)) => {
                    let expected = &product.plans[index];
                    assert_eq!(read.button_ids, expected.buttons);
                    assert_eq!(read.ignored_normal, expected.ignored_normal);
                    assert_eq!(read.ignored_hypershift, expected.ignored_hypershift);
                    assert_eq!(read.slot, slot);
                    assert_eq!(read.strategy, strategy);
                }
                (None, None) => {}
                _ => panic!(
                    "layout {keyboard_layout} did not match the captured product's availability"
                ),
            }
            // The reference fixture queried directly, during runtime layout
            // selection and again during the onboard engine's initialization.
            Command::Edition.encode(&mut encoder).unwrap();
            Command::Edition.encode(&mut encoder).unwrap();
        }
        for raw in u8::MIN..=u8::MAX {
            let proven = product
                .cases
                .iter()
                .any(|case| case.raw == raw && case.plan.is_some());
            assert_eq!(model.slot_read(raw, slot).is_some(), proven);
        }
    }
}
