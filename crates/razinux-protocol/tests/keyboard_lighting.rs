use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    lighting25::{BrightnessReadError, StoredBrightness},
    naga_pro::{Command, Query, Response, lighting::brightness_percent},
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct Capture {
    product_id: u16,
    profiles: u8,
    samples: Vec<Exchange>,
}

#[derive(Deserialize)]
struct Exchange {
    request: String,
    reply: String,
}

fn frame(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
}

fn selector(profile: u8, region: u8) -> StoredBrightness {
    StoredBrightness {
        profile_id: NonZeroU8::new(profile).unwrap(),
        region_id: NonZeroU8::new(region).unwrap(),
    }
}

#[test]
fn shared_codec_matches_loaded_keyboard_middleware_across_profiles_and_regions() {
    // The pinned middleware generated the requests in an offline browser.
    // The USB fixture supplied the replies. This test never opens a device.
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/keyboard-lighting-middleware.json")).unwrap();
    assert_eq!(
        captures
            .iter()
            .map(|capture| capture.product_id)
            .collect::<Vec<_>>(),
        [0x0287, 0x02a6]
    );
    for capture in captures {
        let last = capture.profiles;
        let requests = [
            None,
            Some(selector(1, 7)),
            None,
            Some(selector(last, 7)),
            Some(selector(last, 3)),
        ];
        assert_eq!(capture.samples.len(), requests.len());
        let mut encoder = Protocol25Encoder::default();
        for (sample, request) in capture.samples.iter().zip(requests) {
            let encoded = match request {
                Some(brightness) => brightness.encode(&mut encoder),
                None => Ok(Command::LightingRegions.encode(&mut encoder).unwrap()),
            }
            .unwrap();
            assert_eq!(encoded, frame(&sample.request));

            let response = frame(&sample.reply);
            let reply = decode_reply(&response, &encoded).unwrap();
            if let Some(brightness) = request {
                assert_eq!(brightness_percent(brightness.decode(reply).unwrap()), 51);
            } else {
                let report = Command::LightingRegions.decode(reply).unwrap();
                let Response::LightingRegions { regions } = report else {
                    panic!("Expected lighting regions");
                };
                assert_eq!(
                    regions
                        .iter()
                        .map(|region| region.id.get())
                        .collect::<Vec<_>>(),
                    [7, 3]
                );
            }
        }
        // The shared codec is available independently of native HID admission.
        assert!(!Query::LightingRegions {}.supports_usb_product(capture.product_id));
    }
}

#[test]
fn returns_no_brightness_for_a_different_profile_region_or_failed_reply() {
    let request = selector(4, 3);
    for payload in [&[1, 3, 128][..], &[4, 7, 128][..]] {
        assert_eq!(
            request.decode(Reply {
                status: CommandStatus::Success,
                payload
            }),
            Err(BrightnessReadError::SelectorMismatch)
        );
    }
    assert_eq!(
        request.decode(Reply {
            status: CommandStatus::Success,
            payload: &[4, 3]
        }),
        Err(BrightnessReadError::PayloadLength(2))
    );
    assert_eq!(
        request.decode(Reply {
            status: CommandStatus::Failed,
            payload: &[4, 3, 128]
        }),
        Err(BrightnessReadError::DeviceStatus(CommandStatus::Failed))
    );
}
