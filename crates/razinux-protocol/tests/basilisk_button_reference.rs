//! Verify the pinned Basilisk V3 renderer trace independently of device I/O.
use razinux_protocol::frame25::{Protocol25Encoder, decode_reply};
use razinux_protocol::protocol25::CommandStatus;

fn report(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
}

#[test]
fn basilisk_assignment_frames_match_the_vendor_replay() {
    let mut baseline = Vec::new();
    let mut writes = Vec::new();
    let mut aliases = Vec::new();
    let mut default_reads = Vec::new();
    for line in include_str!("fixtures/basilisk-v3-assignment-replay.hex").lines() {
        let (sent, received) = line.split_once(' ').unwrap();
        let sent = report(sent);
        let received = report(received);
        let [size, class, command] = sent[5..8].try_into().unwrap();
        assert_eq!(class, 2);
        let (slot, selector, layer) = (sent[8], sent[9], sent[10]);
        let arguments = match command {
            0x8c => vec![slot, selector, layer],
            0x0c => vec![slot, selector, layer, 1, 1, sent[13]],
            _ => panic!("unexpected command {command:#x}"),
        };
        let override_size = match size {
            10 => Some(10),
            80 => None,
            _ => panic!("unexpected payload size {size}"),
        };
        let mut codec = Protocol25Encoder::default();
        // The fixture picks frames out of longer sessions. Advance to each
        // retained transaction number before comparing its whole report.
        for _ in 0..sent[1] {
            codec.encode([0, 0, 0], &[], None).unwrap();
        }
        let encoded = codec
            .encode([80, class, command], &arguments, override_size)
            .unwrap();
        assert_eq!(encoded, sent);
        let reply = decode_reply(&received, &encoded).unwrap();
        assert_eq!(reply.status, CommandStatus::Success);
        assert_eq!(reply.payload.len(), usize::from(size));
        assert_eq!(reply.payload[..2], [slot, selector]);
        let reported_layer = reply.payload[2];
        let action = reply.payload[5];
        assert_eq!(reply.payload[3..5], [1, 1]);
        match (command, size) {
            (0x8c, 10) if slot == 1 => {
                assert_eq!(layer, reported_layer);
                baseline.push((selector, layer));
            }
            (0x8c, 10) => aliases.push((slot, selector, layer, reported_layer, action)),
            (0x8c, 80) => default_reads.push((slot, selector, layer, reported_layer, action)),
            (0x0c, 10) => {
                assert_eq!((selector, layer), (4, 1));
                assert_eq!((reported_layer, action), (layer, sent[13]));
                writes.push((slot, action));
            }
            _ => panic!("unexpected report shape {command:#x}/{size}"),
        }
    }
    let selectors = [1, 2, 3, 4, 5, 9, 10, 14, 15, 52, 53, 96, 106];
    let layers: Vec<_> = (0..=1)
        .flat_map(|layer| selectors.map(|selector| (selector, layer)))
        .collect();
    assert_eq!(baseline, layers);
    assert_eq!(writes, [(3, 3), (1, 3), (1, 3), (3, 5), (1, 5), (1, 5)]);
    assert_eq!(aliases, [(3, 4, 1, 0, 4)]);
    assert_eq!(default_reads, [(3, 4, 1, 1, 5)]);
}
