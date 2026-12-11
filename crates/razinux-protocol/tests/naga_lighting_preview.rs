#![cfg(feature = "naga-lighting-write-lab")]

use razinux_protocol::{
    frame25::Protocol25Encoder,
    naga_pro::{
        wired_edit::ExchangeError,
        wired_lighting_preview::{PreviewError, PreviewTransport, preview_static},
    },
};

#[derive(Default)]
struct ShortFrameWrite {
    mode: u8,
    writes: Vec<[u8; 3]>,
}

impl PreviewTransport for ShortFrameWrite {
    type Error = &'static str;

    fn exchange(&mut self, request: &[u8; 90]) -> Result<Vec<u8>, Self::Error> {
        let payload: &[u8] = match (request[6], request[7]) {
            (0, 0x81) => &[2, 1],
            (0, 0x84) => &[self.mode, 0],
            (0, 0xb9) => &[4],
            (5, 0x84) => &[1],
            (15, 0x80) => &[1, 25, 3, 2, 2],
            (15, 0x84) => &[1, 1, 0],
            (15, 0x81) => &[1, 0, 1, 2, 3, 5, 8],
            (15, 0x82) => &[0, 1, 0, 0, 0, 0],
            (0, 0x04) => {
                self.writes.push([request[6], request[7], request[8]]);
                self.mode = request[8];
                &[]
            }
            (15, 0x02) => {
                assert_eq!(self.mode, 3);
                self.writes.push([request[6], request[7], request[8]]);
                &[]
            }
            _ => panic!("unexpected report"),
        };
        let mut reply = Protocol25Encoder::default()
            .encode([payload.len() as u8, request[6], request[7]], payload, None)
            .unwrap();
        reply[0] = 2;
        reply[1] = request[1];
        Ok(reply.to_vec())
    }

    fn send_frame(&mut self, request: &[u8; 90]) -> Result<(), Self::Error> {
        assert_eq!(self.mode, 3);
        self.writes.push([request[6], request[7], request[8]]);
        Err("short frame write")
    }

    fn hold_frame(&mut self) {
        panic!("no frame to hold after a short write");
    }
}

#[test]
fn rejected_frame_cleans_up_while_the_same_connection_remains_available() {
    let mut transport = ShortFrameWrite::default();
    let attempt = preview_static(
        &mut Protocol25Encoder::default(),
        &mut transport,
        [0x24, 0x68, 0xac],
    )
    .unwrap();

    assert_eq!(
        attempt.stream,
        Err(PreviewError::Exchange(ExchangeError::Transport(
            "short frame write"
        )))
    );
    assert_eq!(attempt.reset, Ok(()));
    assert_eq!(attempt.restored, Ok(()));
    assert_eq!(
        transport.writes,
        [[0, 4, 3], [15, 2, 0], [15, 3, 0], [0, 4, 0]]
    );
}
