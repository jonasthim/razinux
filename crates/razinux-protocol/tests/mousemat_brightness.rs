use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError as FrameError},
    mousemat25::{
        BrightnessProtocol, ChromaRegion, Command, EncodeError, Regions, ReplyError, Request,
        Response,
    },
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct ProductGroup {
    products: Vec<u16>,
    operations: Vec<Operation>,
    terminal: Terminal,
    runner_cases: BTreeMap<u16, Vec<RunnerCase>>,
}

#[derive(Deserialize)]
struct Operation {
    operation: String,
    args: Arguments,
    requests: Vec<Vec<u8>>,
    synthetic_replies: Vec<Vec<u8>>,
    result: OriginalBrightness,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arguments {
    profile_id: u8,
    region_id: u8,
    brightness: Option<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OriginalBrightness {
    profile_id: Option<u8>,
    led_class_id: Option<u8>,
    region_id: Option<u8>,
    led_id: Option<u8>,
    brightness: u8,
}

#[derive(Deserialize)]
struct Terminal {
    request: Vec<u8>,
    synthetic_reply: Vec<u8>,
}

#[derive(Deserialize)]
struct RunnerCase {
    args: Vec<serde_json::Value>,
    requests: Vec<Vec<u8>>,
    synthetic_replies: Vec<Vec<u8>>,
}

fn reference() -> Vec<ProductGroup> {
    serde_json::from_str(include_str!("fixtures/mousemat-native-brightness.json")).unwrap()
}

fn compare(
    encoder: &mut Protocol25Encoder,
    protocol: BrightnessProtocol,
    command: Command,
    expected: &[u8],
) -> Request {
    let report = protocol.encode(command, encoder).unwrap();
    assert_eq!(report.body().as_slice(), expected);
    assert_eq!(&report.hid_report()[1..], expected);
    assert_eq!(report.hid_report()[0], 0);
    report
}

fn compare_regions(
    encoder: &mut Protocol25Encoder,
    protocol: BrightnessProtocol,
    expected: &[u8],
    reply: &[u8],
) -> u8 {
    let request = compare(encoder, protocol, Command::Regions, expected);
    let response = request.decode(reply).unwrap();
    let Response::Regions(regions) = response else {
        panic!("Expected a region list");
    };
    match &regions {
        Regions::LegacyLed(ids) => assert_eq!(ids.as_slice(), [5, 9]),
        Regions::Chroma(records) => assert_eq!(
            records,
            &[
                ChromaRegion {
                    id: 5,
                    update_rate: 25,
                    data_type: 1,
                    array_x: 1,
                    array_y: 10,
                },
                ChromaRegion {
                    id: 9,
                    update_rate: 25,
                    data_type: 1,
                    array_x: 1,
                    array_y: 8,
                },
            ]
        ),
    }
    regions.first().unwrap()
}

#[test]
fn original_packet_and_rounding_replay_for_all_seven_mat_models() {
    let groups = reference();
    let products: Vec<_> = groups
        .iter()
        .flat_map(|group| group.products.iter().copied())
        .collect();
    assert_eq!(products, [3072, 3073, 3074, 3076, 3077, 3078, 3080]);
    for group in groups {
        assert_eq!(group.operations.len(), 360);
        for product in group.products {
            let protocol = BrightnessProtocol::for_catalogue_product(product).unwrap();
            let mut encoder = Protocol25Encoder::default();
            for case in &group.operations {
                assert_eq!(case.args.profile_id, 1);
                let mut region = case.args.region_id;
                let discovery = case.operation == "getBrightness" && region == 0;
                if discovery {
                    region = compare_regions(
                        &mut encoder,
                        protocol,
                        &case.requests[0],
                        &case.synthetic_replies[0],
                    );
                }
                let command = match case.operation.as_str() {
                    "getBrightness" => Command::Read { region },
                    "setBrightness" => Command::Write {
                        region,
                        percent: case.args.brightness.unwrap(),
                    },
                    name => panic!("Unexpected operation {name}"),
                };
                let expected = case.requests.last().unwrap();
                let request = compare(&mut encoder, protocol, command, expected);
                if case.synthetic_replies.len() > case.requests.len() {
                    let busy = &case.synthetic_replies[case.synthetic_replies.len() - 2];
                    assert_eq!(
                        request.decode(busy),
                        Err(ReplyError::DeviceStatus {
                            status: 1,
                            retry: true,
                        })
                    );
                }
                let reply = case.synthetic_replies.last().unwrap();
                let Response::Brightness(brightness) = request.decode(reply).unwrap() else {
                    panic!("Expected a brightness reply");
                };
                assert_eq!(case.result.profile_id.or(case.result.led_class_id), Some(1));
                assert_eq!(
                    case.result.region_id.or(case.result.led_id),
                    Some(brightness.region)
                );
                assert_eq!(brightness.percent, case.result.brightness);
                assert_eq!(brightness.raw, reply[10]);
                let mut prefixed = vec![0];
                prefixed.extend(reply);
                assert_eq!(
                    request.decode(&prefixed),
                    Ok(Response::Brightness(brightness))
                );
            }
            let terminal = compare(
                &mut encoder,
                protocol,
                Command::Read { region: 5 },
                &group.terminal.request,
            );
            assert_eq!(
                terminal.decode(&group.terminal.synthetic_reply),
                Err(ReplyError::DeviceStatus {
                    status: 5,
                    retry: false,
                })
            );

            let runner_cases = &group.runner_cases[&product];
            assert_eq!(runner_cases.len(), 7);
            for case in runner_cases {
                let configured = protocol.configured_region();
                let mut region = configured;
                if region == 0 {
                    region = compare_regions(
                        &mut encoder,
                        protocol,
                        &case.requests[0],
                        &case.synthetic_replies[0],
                    );
                }
                let get_index = case.requests.len() - 2;
                let request = compare(
                    &mut encoder,
                    protocol,
                    Command::Read { region },
                    &case.requests[get_index],
                );
                assert!(matches!(
                    request.decode(&case.synthetic_replies[get_index]),
                    Ok(Response::Brightness(_))
                ));
                let percent = u8::try_from(case.args[4].as_u64().unwrap()).unwrap();
                let write_index = case.requests.len() - 1;
                let request = compare(
                    &mut encoder,
                    protocol,
                    Command::Write {
                        region: configured,
                        percent,
                    },
                    &case.requests[write_index],
                );
                let Response::Brightness(brightness) = request
                    .decode(&case.synthetic_replies[write_index])
                    .unwrap()
                else {
                    panic!("Expected write acknowledgement");
                };
                assert_eq!(brightness.percent, percent);
            }
        }
    }
    assert!(BrightnessProtocol::for_catalogue_product(3075).is_none());
}

fn with_checksum(frame: &mut [u8]) {
    frame[88] = frame[2..88].iter().fold(0, |acc, byte| acc ^ byte);
}

#[test]
fn invalid_percent_and_malformed_replies_are_rejected() {
    let groups = reference();
    for group in groups {
        let protocol = BrightnessProtocol::for_catalogue_product(group.products[0]).unwrap();
        let mut encoder = Protocol25Encoder::default();
        for percent in [101, 255] {
            assert_eq!(
                protocol.encode(Command::Write { region: 5, percent }, &mut encoder),
                Err(EncodeError::Percent(percent))
            );
        }
        let mut list_encoder = Protocol25Encoder::default();
        let list = protocol
            .encode(Command::Regions, &mut list_encoder)
            .unwrap();
        let discovery_case = group
            .operations
            .iter()
            .find(|case| case.operation == "getBrightness" && case.args.region_id == 0)
            .unwrap();
        let mut list_reply = discovery_case.synthetic_replies[0].clone();
        list_reply[1] = 0;
        match protocol {
            BrightnessProtocol::LegacyLed => {
                list_reply[8] = 3;
                with_checksum(&mut list_reply);
                assert_eq!(
                    list.decode(&list_reply),
                    Err(ReplyError::RegionCount {
                        reported: 3,
                        received: 2
                    })
                );
            }
            BrightnessProtocol::Chroma => {
                list_reply[5] = 9;
                with_checksum(&mut list_reply);
                assert_eq!(
                    list.decode(&list_reply),
                    Err(ReplyError::RegionListLength(9))
                );
            }
        }
        let first = &group.operations[0];
        let discovery = protocol.configured_region() == 0;
        if discovery {
            compare_regions(
                &mut encoder,
                protocol,
                &first.requests[0],
                &first.synthetic_replies[0],
            );
        }
        let request = compare(
            &mut encoder,
            protocol,
            Command::Read { region: 5 },
            first.requests.last().unwrap(),
        );
        let original = first.synthetic_replies.last().unwrap();
        let mut malformed = original.clone();
        malformed[5] = 2;
        with_checksum(&mut malformed);
        assert_eq!(
            request.decode(&malformed),
            Err(ReplyError::BrightnessLength(2))
        );
        malformed = original.clone();
        malformed[9] = 9;
        with_checksum(&mut malformed);
        assert_eq!(
            request.decode(&malformed),
            Err(ReplyError::Selector {
                profile: 1,
                region: 9
            })
        );
        malformed = original.clone();
        malformed[88] ^= 1;
        assert_eq!(
            request.decode(&malformed),
            Err(ReplyError::Frame(FrameError::Checksum))
        );
        malformed = original.clone();
        malformed[1] = (malformed[1] + 1) % 31;
        assert_eq!(
            request.decode(&malformed),
            Err(ReplyError::Frame(FrameError::Correlation))
        );
        let mut prefixed = vec![7];
        prefixed.extend(original);
        assert_eq!(
            request.decode(&prefixed),
            Err(ReplyError::Frame(FrameError::ReportId(7)))
        );
    }
}
