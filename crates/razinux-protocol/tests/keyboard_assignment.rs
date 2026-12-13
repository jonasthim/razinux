use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    keyboard25::{
        Assignment, Command, KeyPosition, RequestError, Response, ResponseError,
        SingleAssignmentSize,
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    product_id: u16,
    exchanges: Vec<Exchange>,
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

#[test]
fn matches_pinned_keyboard_assignment_requests_and_preserves_returned_layers() {
    // Both sets of requests came from the pinned middleware. The browser
    // supplied in-memory responses and never opened a device.
    let captures: Vec<Capture> =
        serde_json::from_str(include_str!("fixtures/keyboard-assignment-middleware.json")).unwrap();
    assert_eq!(
        captures
            .iter()
            .map(|capture| capture.product_id)
            .collect::<Vec<_>>(),
        [647, 678]
    );

    let class_id = 42;
    let key = KeyPosition { id: 30, mode: 0 };
    let batch = [key, KeyPosition { id: 31, mode: 1 }];
    let read = Command::Read {
        class_id,
        key,
        size: SingleAssignmentSize::Default,
    };
    let write = |data| Command::Write {
        class_id,
        key,
        function_id: 2,
        data,
        size: SingleAssignmentSize::Default,
    };
    let commands = [
        Command::List {
            class_id,
            selectors: [0, 0],
        },
        read,
        Command::ReadBatch {
            class_id,
            keys: &batch,
        },
        write(&[7]),
        read,
        write(&[4]),
        read,
    ];
    let before_data = [4, 0, 0, 0, 0];
    let changed_data = [7, 0, 0, 0, 0];
    let single = |data| Response::Single {
        class_id,
        assignment: Assignment {
            key,
            function_id: 2,
            reported_size: 1,
            data,
        },
    };

    for capture in captures {
        let expected = [
            Response::List {
                class_id,
                mode: 0,
                key_ids: &[30, 31],
            },
            single(&before_data),
            Response::Batch {
                class_id,
                assignments: vec![
                    Assignment {
                        key,
                        function_id: 2,
                        reported_size: 1,
                        data: &before_data,
                    },
                    Assignment {
                        key: KeyPosition { id: 31, mode: 2 },
                        function_id: 2,
                        reported_size: 1,
                        data: &[6, 0, 0, 0, 0],
                    },
                ],
            },
            single(&changed_data),
            single(&changed_data),
            single(&before_data),
            single(&before_data),
        ];
        let mut encoder = Protocol25Encoder::default();
        assert_eq!(capture.exchanges.len(), commands.len());
        for ((exchange, command), response) in capture.exchanges.iter().zip(commands).zip(expected)
        {
            let request = command.encode(&mut encoder).unwrap();
            assert_eq!(request, frame(&exchange.request));
            let captured = frame(&exchange.reply);
            assert_eq!(
                command
                    .decode(decode_reply(&captured, &request).unwrap())
                    .unwrap(),
                response
            );
        }
    }
}

#[test]
fn bounds_batch_and_assignment_requests_before_they_consume_a_transaction() {
    let keys = [KeyPosition { id: 31, mode: 2 }; 9];
    let mut encoder = Protocol25Encoder::default();
    let batch = |keys| Command::ReadBatch { class_id: 4, keys };
    let write = |data, size| Command::Write {
        class_id: 4,
        key: keys[0],
        function_id: 2,
        data,
        size,
    };

    assert_eq!(
        batch(&keys).encode(&mut encoder),
        Err(RequestError::BatchSize(9))
    );
    assert_eq!(
        write(&[0; 76], SingleAssignmentSize::Default).encode(&mut encoder),
        Err(RequestError::AssignmentSize(76))
    );
    assert_eq!(
        write(&[0; 6], SingleAssignmentSize::Onboard).encode(&mut encoder),
        Err(RequestError::AssignmentSize(6))
    );
    let empty = batch(&[]).encode(&mut encoder).unwrap();
    assert_eq!(empty[1], 0);
    assert_eq!(empty[5], 1);
    let largest_batch = batch(&keys[..8]).encode(&mut encoder).unwrap();
    assert_eq!(largest_batch[5], 73);
    assert_eq!(&largest_batch[72..81], &[31, 2, 0, 0, 0, 0, 0, 0, 0]);
    let largest_write = write(&[0xab; 75], SingleAssignmentSize::Default)
        .encode(&mut encoder)
        .unwrap();
    assert_eq!(largest_write[5], 80);
    assert_eq!(&largest_write[8..13], &[4, 31, 2, 2, 75]);
    assert_eq!(&largest_write[13..88], &[0xab; 75]);
}

#[test]
fn rejects_incomplete_rows_and_failed_responses() {
    let key = KeyPosition { id: 31, mode: 1 };
    let read = Command::Read {
        class_id: 4,
        key,
        size: SingleAssignmentSize::Default,
    };
    let batch = Command::ReadBatch {
        class_id: 4,
        keys: &[key],
    };
    let decode = |payload| Reply {
        status: CommandStatus::Success,
        payload,
    };
    assert_eq!(
        read.decode(decode(&[4, 31, 1, 2])),
        Err(ResponseError::PayloadLength(4))
    );
    assert_eq!(
        batch.decode(decode(&[4, 31, 1, 2, 1, 6])),
        Err(ResponseError::PayloadLength(6))
    );
    assert_eq!(
        read.decode(Reply {
            status: CommandStatus::Failed,
            payload: &[4; 10]
        }),
        Err(ResponseError::DeviceStatus(CommandStatus::Failed))
    );
    let response = read.decode(decode(&[4, 31, 2, 2, 1, 6])).unwrap();
    assert_eq!(
        response,
        Response::Single {
            class_id: 4,
            assignment: Assignment {
                key: KeyPosition { id: 31, mode: 2 },
                function_id: 2,
                reported_size: 1,
                data: &[6],
            }
        }
    );
}

#[test]
fn matches_huntsman_onboard_readback_even_when_a_write_is_refused() {
    // The pinned onboard runner made 20 identical attempts for slot 5. The
    // fixture retains one copy of that exchange. The codec sends no retries.
    let exchanges: Vec<Exchange> =
        serde_json::from_str(include_str!("fixtures/huntsman-onboard-assignment.json")).unwrap();
    let key = KeyPosition { id: 30, mode: 0 };
    let size = SingleAssignmentSize::Onboard;
    let changed = [0, 7];
    let original = [0, 4];
    let phases = [
        (Some(&changed[..]), [Some(7), None, Some(7)]),
        (None, [Some(7), Some(4), Some(7)]),
        (Some(&original[..]), [Some(4); 3]),
        (None, [Some(4); 3]),
    ];
    let mut encoder = Protocol25Encoder::default();
    assert_eq!(exchanges.len(), phases.len() * 3);

    for ((data, expected), samples) in phases.into_iter().zip(exchanges.chunks_exact(3)) {
        for ((class_id, value), sample) in [3, 5, 1].into_iter().zip(expected).zip(samples) {
            let command = match data {
                Some(data) => Command::Write {
                    class_id,
                    key,
                    function_id: 2,
                    data,
                    size,
                },
                None => Command::Read {
                    class_id,
                    key,
                    size,
                },
            };
            let request = command.encode(&mut encoder).unwrap();
            assert_eq!(request, frame(&sample.request));
            let captured = frame(&sample.reply);
            let response = command.decode(decode_reply(&captured, &request).unwrap());
            match value {
                Some(value) => assert_eq!(
                    response.unwrap(),
                    Response::Single {
                        class_id,
                        assignment: Assignment {
                            key,
                            function_id: 2,
                            reported_size: 2,
                            data: &[0, value, 0, 0, 0],
                        },
                    }
                ),
                None => assert_eq!(
                    response,
                    Err(ResponseError::DeviceStatus(CommandStatus::Failed))
                ),
            }
        }
    }
}
