use razinux::{
    input_worker::{RecorderRead, RecorderWait},
    resident_recording::convert,
};
use razinux_platform::input_capture::{CaptureRead, InputFrame, InputLoss, InputSample};
use razinux_service::recording::Read;
#[test]
fn production_bridge_preserves_linux_fields_and_all_terminal_outcomes() {
    let sample = InputSample {
        at_us: 123456,
        event_type: 2,
        code: 11,
        value: -17,
    };
    match convert(RecorderRead::Input(CaptureRead::Frame(InputFrame {
        report_at_us: 123457,
        events: vec![sample],
    }))) {
        Read::Frame(frame) => {
            assert_eq!(frame.report_at_us, 123457);
            assert_eq!(frame.samples.len(), 1);
            let s = &frame.samples[0];
            assert_eq!(
                (s.at_us, s.event_type, s.code, s.value),
                (123456, 2, 11, -17)
            );
        }
        _ => panic!("frame lost"),
    }
    assert!(matches!(
        convert(RecorderRead::Waiting(RecorderWait::PartialFrame)),
        Read::Waiting
    ));
    assert!(matches!(
        convert(RecorderRead::Started { at_us: 37 }),
        Read::Started { at_us: 37 }
    ));
    assert!(matches!(
        convert(RecorderRead::Input(CaptureRead::Pending {
            partial_frame: true
        })),
        Read::Pending {
            partial_frame: true
        }
    ));
    assert!(matches!(
        convert(RecorderRead::Input(CaptureRead::Lost(
            InputLoss::SynDropped
        ))),
        Read::Ended
    ));
    assert!(matches!(
        convert(RecorderRead::Input(CaptureRead::Closed)),
        Read::Ended
    ));
}
