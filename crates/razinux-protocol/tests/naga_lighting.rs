use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    naga_pro::{
        Command, Error, Query, RECEIVER_PRODUCT_ID, Response, WIRED_PRODUCT_ID, effects,
        lighting::brightness_percent,
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct Capture {
    request: String,
    reply: String,
}

fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&hex[start..start + 2], 16).unwrap())
        .collect()
}

#[test]
fn wired_lighting_getters_match_the_full_physical_reports() {
    let capture: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-lighting.json")).unwrap();
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..7 {
        Command::FirmwareVersion.encode(&mut encoder).unwrap();
    }
    let requests = [
        Query::LightingRegions {},
        Query::SlotOneBrightness {
            region: NonZeroU8::new(1).unwrap(),
        },
        Query::SlotOneBrightness {
            region: NonZeroU8::new(4).unwrap(),
        },
        Query::SlotOneBrightness {
            region: NonZeroU8::new(5).unwrap(),
        },
        Query::LightingRegions {},
    ];
    assert_eq!(capture.len(), requests.len());
    for (sample, query) in capture.iter().zip(requests) {
        assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
        assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
        let command = Command::from(query);
        let sent = command.encode(&mut encoder).unwrap();
        assert_eq!(sent.as_slice(), bytes(&sample.request));
        let answer = bytes(&sample.reply);
        let decoded = command
            .decode(decode_reply(&answer, &sent).unwrap())
            .unwrap();
        assert!(query.matches_response(&decoded));
        match decoded {
            Response::LightingRegions { regions } => assert_eq!(
                regions
                    .into_iter()
                    .map(|r| (r.id.get(), r.update_rate, r.data_type, r.array_x, r.array_y))
                    .collect::<Vec<_>>(),
                [(1, 25, 3, 2, 2), (4, 25, 3, 11, 11), (5, 25, 3, 11, 11)]
            ),
            Response::SlotOneBrightness { raw, .. } => assert_eq!(raw, 0),
            other => panic!("Unexpected lighting response: {other:?}"),
        }
    }
}

#[test]
fn brightness_selectors_match_the_wired_physical_reports() {
    // These are the six GET exchanges from the wired firmware 2.1.0.0
    // capture described in docs/research/naga-lighting.md.
    let captures: Vec<Capture> = serde_json::from_str(include_str!(
        "fixtures/naga-wired-brightness-selectors.json"
    ))
    .unwrap();
    for (capture, (selector, region, raw)) in captures.iter().zip([
        (0, 1, 191),
        (1, 1, 191),
        (0, 4, 191),
        (1, 4, 191),
        (0, 5, 0),
        (1, 5, 0),
    ]) {
        let region = NonZeroU8::new(region).unwrap();
        let (query, expected) = if selector == 0 {
            assert!(!Query::LiveBrightness { region }.supports_usb_product(RECEIVER_PRODUCT_ID));
            assert!(!Query::LiveBrightness { region }.supports_usb_product(0x008a));
            (
                Query::LiveBrightness { region },
                Response::LiveBrightness { region, raw },
            )
        } else {
            (
                Query::SlotOneBrightness { region },
                Response::SlotOneBrightness { region, raw },
            )
        };
        assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
        let request = bytes(&capture.request);
        let mut encoder = Protocol25Encoder::default();
        for _ in 0..request[1] {
            Command::FirmwareVersion.encode(&mut encoder).unwrap();
        }
        let command = Command::from(query);
        let sent = command.encode(&mut encoder).unwrap();
        assert_eq!(sent.as_slice(), request);
        let answer = bytes(&capture.reply);
        let decoded = command
            .decode(decode_reply(&answer, &sent).unwrap())
            .unwrap();
        assert_eq!(decoded, expected);
        assert!(query.matches_response(&decoded));
    }
    assert_eq!(captures.len(), 6);

    let region = NonZeroU8::MIN;
    assert_eq!(
        Command::LiveBrightness { region }.decode(Reply {
            status: CommandStatus::Success,
            payload: &[1, 1, 191],
        }),
        Err(Error::SelectorMismatch)
    );
    assert!(
        !Query::LiveBrightness { region }
            .matches_response(&Response::SlotOneBrightness { region, raw: 191 })
    );
}

#[test]
fn host_lighting_override_matches_the_wired_physical_getters() {
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-host-lighting.json")).unwrap();
    let query = Query::ForceChromaControl {};
    assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
    assert!(!query.supports_usb_product(RECEIVER_PRODUCT_ID));
    assert!(!query.supports_usb_product(0x008a));
    assert_eq!(captures.len(), 2);
    for capture in captures {
        let request = bytes(&capture.request);
        let mut encoder = Protocol25Encoder::default();
        for _ in 0..request[1] {
            Command::FirmwareVersion.encode(&mut encoder).unwrap();
        }
        let command = Command::from(query);
        let sent = command.encode(&mut encoder).unwrap();
        assert_eq!(sent.as_slice(), request);
        let answer = bytes(&capture.reply);
        let decoded = command
            .decode(decode_reply(&answer, &sent).unwrap())
            .unwrap();
        assert_eq!(decoded, Response::ForceChromaControl { raw: 1 });
        assert!(query.matches_response(&decoded));
    }
}

#[test]
fn invalid_region_rows_and_mismatched_selectors_are_rejected() {
    for payload in [
        &[1, 25, 3, 2][..],
        &[0, 25, 3, 2, 2][..],
        &[1, 25, 3, 2, 2, 1, 25, 3, 2, 2][..],
        &[1; 85][..],
    ] {
        assert_eq!(
            Command::LightingRegions.decode(Reply {
                status: CommandStatus::Success,
                payload
            }),
            Err(Error::LightingRegions)
        );
    }

    let command = Command::SlotOneBrightness {
        region: NonZeroU8::new(4).unwrap(),
    };
    for payload in [&[2, 4, 0][..], &[1, 5, 0][..]] {
        assert_eq!(
            command.decode(Reply {
                status: CommandStatus::Success,
                payload
            }),
            Err(Error::SelectorMismatch)
        );
    }
    assert!(matches!(
        command.decode(Reply {
            status: CommandStatus::Success,
            payload: &[1, 4]
        }),
        Err(Error::PayloadLength { .. })
    ));
    for raw in 0..=u8::MAX {
        assert_eq!(
            brightness_percent(raw),
            (f64::from(raw) / 255.0 * 100.0).ceil() as u8
        );
    }
}

#[test]
fn lighting_effect_batch_matches_physical_reports_without_rewriting_profile() {
    let capture: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/naga-wired-effects.json")).unwrap();
    let mut capture = capture.iter();
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..7 {
        Command::FirmwareVersion.encode(&mut encoder).unwrap();
    }
    let samples = effects::read(|query| {
        assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
        assert_eq!(
            query.supports_usb_product(RECEIVER_PRODUCT_ID),
            matches!(query, Query::LightingRegions {})
        );
        let sample = capture.next().expect("query in physical capture");
        let command = Command::from(query);
        let sent = command.encode(&mut encoder).unwrap();
        assert_eq!(sent.as_slice(), bytes(&sample.request));
        let answer = bytes(&sample.reply);
        let value = command.decode(decode_reply(&answer, &sent).unwrap())?;
        assert!(query.matches_response(&value));
        Ok::<_, Error>(value)
    })
    .unwrap();
    assert!(capture.next().is_none());
    assert_eq!(samples.len(), 3);
    let mut observation = effects::Observation { samples };
    assert!(observation.is_valid());
    for (sample, (region, id)) in observation.samples.iter().zip([(1, 0), (4, 0), (5, 3)]) {
        assert_eq!(sample.region.id.get(), region);
        assert_eq!(sample.available_ids, [0, 1, 2, 3, 5, 8]);
        assert_eq!(sample.selector_zero, sample.selector_one);
        let report = &sample.selector_one;
        assert_eq!((report.returned_profile, report.effect_id), (0, id));
        assert_eq!((report.flags, report.rate, report.colour_count), (0, 0, 0));
        assert_eq!(report.trailing_bytes, [0; 6]);
    }
    observation.samples.push(observation.samples[0].clone());
    assert!(!observation.is_valid());
}

#[test]
fn effect_queries_reject_wrong_regions_and_impossible_lengths() {
    let region = NonZeroU8::new(1).unwrap();
    let list = Command::LightingEffectList { region };
    let query = Query::LightingEffect {
        region,
        profile: effects::ProfileSelector::One,
    };
    let effect = Command::from(query);
    for (command, payload, expected) in [
        (list, &[4, 1, 3][..], Error::SelectorMismatch),
        (list, &[][..], Error::LightingEffectLength(0)),
        (effect, &[0, 4, 3, 0, 0, 0][..], Error::SelectorMismatch),
        (effect, &[0, 1, 3, 0, 0][..], Error::LightingEffectLength(5)),
        (effect, &[0; 81][..], Error::LightingEffectLength(81)),
    ] {
        assert_eq!(
            command.decode(Reply {
                status: CommandStatus::Success,
                payload
            }),
            Err(expected)
        );
    }
    let report = effect
        .decode(Reply {
            status: CommandStatus::Success,
            payload: &[0, 1, 3, 0, 0, 0],
        })
        .unwrap();
    assert!(query.matches_response(&report));
    assert!(
        !Query::LightingEffect {
            region,
            profile: effects::ProfileSelector::Zero
        }
        .matches_response(&report)
    );
}
