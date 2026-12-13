use razinux_protocol::keyboard25::huntsman_actuation::adjustment::notification::{
    DecodeError, Notification, Setting, Tracker, Transition, decode,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Replay {
    name: String,
    factory_preset: bool,
    frames: Vec<Vec<u8>>,
    events: Vec<(String, String)>,
}

#[test]
fn adjustment_events_match_the_pinned_parser_and_handler() {
    let cases: Vec<Replay> = serde_json::from_str(include_str!(
        "../fixtures/huntsman-adjustment-notifications.json"
    ))
    .unwrap();
    for case in cases {
        let mut tracker = Tracker::default();
        let actual: Vec<_> = case
            .frames
            .iter()
            .filter_map(|frame| {
                decode(frame)
                    .unwrap()
                    .and_then(|notification| tracker.observe(notification, case.factory_preset))
            })
            .map(|event| {
                let (action, setting) = match event {
                    Transition::Entered(value) => ("ON_ENTER_ADJUSTMENT_MODE", value),
                    Transition::Finished(value) => ("ON_FINISH_ADJUSTMENT", value),
                };
                let setting = match setting {
                    Setting::Actuation => "actuation",
                    Setting::RapidTrigger => "rapidTrigger",
                };
                (action.to_owned(), setting.to_owned())
            })
            .collect();
        assert_eq!(actual, case.events, "{}", case.name);
    }
}

#[test]
fn truncated_and_non_binary_adjustment_reports_are_rejected() {
    assert_eq!(decode(&[5, 66]), Err(DecodeError::Truncated));
    assert_eq!(decode(&[5, 66, 0]), Err(DecodeError::Truncated));
    assert_eq!(
        decode(&[5, 66, 2, 0]),
        Err(DecodeError::InvalidFlags([2, 0]))
    );
    assert_eq!(
        decode(&[5, 66, 0, 255]),
        Err(DecodeError::InvalidFlags([0, 255]))
    );
}

#[test]
fn only_the_direct_bridge_report_selects_adjustment_flags() {
    assert_eq!(decode(&[9, 66, 1, 0]), Ok(None));
    assert_eq!(decode(&[4, 66, 1, 0]), Ok(None));
    assert_eq!(
        decode(&[5, 66, 1, 0, 42]),
        Ok(Some(Notification::Active(Setting::Actuation)))
    );
}
