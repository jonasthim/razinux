use crate::{device_worker::Session, diagnostics::device_lock_directory};
use razinux_core::ipc::{NagaConnectionObservation as Observation, NagaIdentityKey};
use razinux_platform::hid::{ControlDevice, discover_naga_controls};
use razinux_protocol::naga_pro::{
    Query, RECEIVER_PRODUCT_ID, ReportedSerial, Response, WIRED_PRODUCT_ID,
};
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::OsStrExt,
    process::ExitCode,
};

const USAGE: &str = "Usage: razinux naga-connection-status [--wired DEVICE --receiver DEVICE]";

pub(super) fn command(args: &[OsString]) -> ExitCode {
    let (wired_path, receiver_path) = match args {
        [] => (None, None),
        [help] if help == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [wired_flag, wired, receiver_flag, receiver]
            if wired_flag == "--wired" && receiver_flag == "--receiver" =>
        {
            (Some(wired.as_os_str()), Some(receiver.as_os_str()))
        }
        [receiver_flag, receiver, wired_flag, wired]
            if wired_flag == "--wired" && receiver_flag == "--receiver" =>
        {
            (Some(wired.as_os_str()), Some(receiver.as_os_str()))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match observe_devices(wired_path, receiver_path) {
        Ok(observation) => {
            match observation {
                Observation::ReceiverInactive => println!("Receiver has no active mouse link."),
                Observation::ReceiverLinkUnknown { raw } => {
                    println!("Receiver reported an unknown link state ({raw}).");
                }
                Observation::ReceiverLinkChanged => {
                    println!("Receiver link changed during the identity check.");
                }
                Observation::ReceiverSerialChanged => {
                    println!("Receiver mouse serial changed during the identity check.");
                }
                Observation::SerialUnavailable => {
                    println!("A usable mouse serial was unavailable for comparison.");
                }
                Observation::MatchingSerials => {
                    println!("Wired mouse and active receiver reported the same mouse serial.");
                }
                Observation::DifferentSerials => {
                    println!("Wired mouse and active receiver reported different mouse serials.");
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Naga Pro identity check: {error}");
            ExitCode::FAILURE
        }
    }
}

fn observe_devices(
    wired_path: Option<&OsStr>,
    receiver_path: Option<&OsStr>,
) -> Result<Observation, String> {
    let devices = discover_naga_controls().map_err(|error| error.to_string())?;
    let wired = select(&devices, WIRED_PRODUCT_ID, wired_path)?;
    let receiver = select(&devices, RECEIVER_PRODUCT_ID, receiver_path)?;
    let runtime = device_lock_directory();
    let mut receiver = Session::open(receiver, &runtime)?;
    observe(
        |query| receiver.query(query),
        || Session::open(wired, &runtime)?.query(Query::Serial {}),
    )
}

fn select<'a>(
    devices: &'a [ControlDevice],
    product: u16,
    path: Option<&OsStr>,
) -> Result<&'a ControlDevice, String> {
    let mut matches = devices.iter().filter(|device| {
        device.product_id() == product
            && path.is_none_or(|path| device.path().to_bytes() == path.as_bytes())
    });
    match (matches.next(), matches.next()) {
        (Some(device), None) => Ok(device),
        (None, _) => Err(format!(
            "No matching USB control interface for 1532:{product:04x}. Run razinux hid-devices."
        )),
        _ => Err(format!(
            "Multiple USB control interfaces for 1532:{product:04x}. Select both with --wired and --receiver."
        )),
    }
}

pub(crate) fn observe(
    mut receiver: impl FnMut(Query) -> Result<Response, String>,
    wired_serial: impl FnOnce() -> Result<Response, String>,
) -> Result<Observation, String> {
    match link(receiver(Query::ReceiverLink {})?)? {
        0 => return Ok(Observation::ReceiverInactive),
        1 => {}
        raw => return Ok(Observation::ReceiverLinkUnknown { raw }),
    }

    let first = serial(receiver(Query::Serial {})?)?;
    let wired = serial(wired_serial()?)?;
    let repeated = serial(receiver(Query::Serial {})?)?;
    if link(receiver(Query::ReceiverLink {})?)? != 1 {
        return Ok(Observation::ReceiverLinkChanged);
    }
    Ok(match (first, repeated, wired) {
        (Some(first), Some(repeated), _) if first != repeated => Observation::ReceiverSerialChanged,
        (Some(receiver), Some(_), Some(wired)) if wired == receiver => Observation::MatchingSerials,
        (Some(_), Some(_), Some(_)) => Observation::DifferentSerials,
        _ => Observation::SerialUnavailable,
    })
}

fn link(response: Response) -> Result<u8, String> {
    match response {
        Response::ReceiverLink { raw } => Ok(raw),
        _ => Err("Invalid receiver link reply".into()),
    }
}

pub(crate) fn wired_identity(
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaIdentityKey, String> {
    let before = mode(query(Query::DeviceMode {})?)?;
    let first = serial(query(Query::Serial {})?)?;
    let second = serial(query(Query::Serial {})?)?;
    let after = mode(query(Query::DeviceMode {})?)?;
    if before != after {
        return Err("Wired mouse mode changed during the identity read".into());
    }

    match (first, second) {
        (Some(first), Some(second)) if first == second => {
            let mut hash = Sha256::new();
            hash.update(b"razinux:naga-pro:reported-serial:v1\0");
            hash.update(first);
            Ok(NagaIdentityKey(hash.finalize().into()))
        }
        (Some(_), Some(_)) => Err("Wired mouse serial changed during the identity read".into()),
        _ => Err("A usable wired mouse serial was unavailable".into()),
    }
}

fn mode(response: Response) -> Result<(u8, u8), String> {
    match response {
        Response::DeviceMode { mode, parameter } => Ok((mode, parameter)),
        _ => Err("Invalid wired mouse mode reply".into()),
    }
}

fn serial(response: Response) -> Result<Option<[u8; 22]>, String> {
    let Response::Serial {
        value: ReportedSerial { raw },
    } = response
    else {
        return Err("Invalid serial reply".into());
    };
    // Both measured transports return printable ASCII followed by NUL
    // padding. Reject ambiguous forms and compare the complete raw replies.
    let serial = raw.split(|byte| *byte == 0).next().unwrap_or_default();
    let label = serial.trim_ascii();
    let usable = raw[serial.len()..].iter().all(|byte| *byte == 0)
        && serial.iter().all(|byte| (32..=126).contains(byte))
        && label.iter().any(|&byte| !matches!(byte, b' ' | b'0'))
        && !label.eq_ignore_ascii_case(b"NOSERIALNUMBER");
    Ok(usable.then_some(raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn reply(text: &[u8]) -> Response {
        let mut raw = [0; 22];
        raw[..text.len()].copy_from_slice(text);
        Response::Serial {
            value: ReportedSerial { raw },
        }
    }

    fn identify(first: &[u8], second: &[u8], final_mode: u8) -> Result<NagaIdentityKey, String> {
        let mut responses = [
            (
                Query::DeviceMode {},
                Response::DeviceMode {
                    mode: 0,
                    parameter: 0,
                },
            ),
            (Query::Serial {}, reply(first)),
            (Query::Serial {}, reply(second)),
            (
                Query::DeviceMode {},
                Response::DeviceMode {
                    mode: final_mode,
                    parameter: 0,
                },
            ),
        ]
        .into_iter();
        let result = wired_identity(|query| {
            let (expected, response) = responses.next().unwrap();
            assert_eq!(query, expected);
            Ok(response)
        });
        assert!(responses.next().is_none());
        result
    }

    #[test]
    fn the_wired_identity_requires_two_matching_usable_serials_and_a_stable_mode() {
        let serial = b"WIRED-IDENTITY-A";
        let first = identify(serial, serial, 0).unwrap();
        assert_eq!(first, identify(serial, serial, 0).unwrap());
        let encoded = first.to_string();
        assert_eq!(encoded.len(), 64);
        assert!(encoded.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(
            first,
            identify(b"WIRED-IDENTITY-B", b"WIRED-IDENTITY-B", 0).unwrap()
        );
        assert!(
            identify(serial, b"WIRED-IDENTITY-B", 0)
                .unwrap_err()
                .contains("serial changed")
        );
        assert!(
            identify(serial, serial, 1)
                .unwrap_err()
                .contains("mode changed")
        );
        for invalid in [
            b"".as_slice(),
            b"000000000000",
            b"NOSERIALNUMBER",
            b"abc\0extra",
        ] {
            assert!(
                identify(invalid, invalid, 0)
                    .unwrap_err()
                    .contains("unavailable")
            );
        }
    }

    fn compare(first: &[u8], repeated: &[u8], wired: &[u8], final_link: u8) -> Observation {
        let receiver_queries = Cell::new(0);
        let mut expected = [
            (Query::ReceiverLink {}, Response::ReceiverLink { raw: 1 }),
            (Query::Serial {}, reply(first)),
            (Query::Serial {}, reply(repeated)),
            (
                Query::ReceiverLink {},
                Response::ReceiverLink { raw: final_link },
            ),
        ]
        .into_iter();
        let result = observe(
            |query| {
                let (expected, response) = expected.next().unwrap();
                assert_eq!(query, expected);
                receiver_queries.set(receiver_queries.get() + 1);
                Ok(response)
            },
            || {
                assert_eq!(receiver_queries.get(), 2);
                Ok(reply(wired))
            },
        )
        .unwrap();
        assert!(expected.next().is_none());
        result
    }

    #[test]
    fn inactive_and_unknown_links_do_not_query_any_serial() {
        for (raw, expected) in [
            (0, Observation::ReceiverInactive),
            (2, Observation::ReceiverLinkUnknown { raw: 2 }),
        ] {
            assert_eq!(
                observe(
                    |query| {
                        assert_eq!(query, Query::ReceiverLink {});
                        Ok(Response::ReceiverLink { raw })
                    },
                    || panic!("inactive receiver cannot identify a paired mouse"),
                )
                .unwrap(),
                expected
            );
        }
    }

    #[test]
    fn only_a_stable_active_receiver_with_usable_equal_serials_matches() {
        let cable = b"example-cable";
        let other = b"example-other";
        assert_eq!(
            compare(cable, cable, cable, 1),
            Observation::MatchingSerials
        );
        assert_eq!(
            compare(other, other, cable, 1),
            Observation::DifferentSerials
        );
        assert_eq!(
            compare(cable, other, cable, 1),
            Observation::ReceiverSerialChanged
        );
        assert_eq!(
            compare(cable, cable, cable, 0),
            Observation::ReceiverLinkChanged
        );
        for missing in [
            &b""[..],
            b"000000",
            b"000 000",
            b"noSerialNumber",
            b"example\0cable",
            b"foo\xff",
        ] {
            assert_eq!(
                compare(missing, missing, cable, 1),
                Observation::SerialUnavailable
            );
            assert_eq!(
                compare(cable, cable, missing, 1),
                Observation::SerialUnavailable
            );
        }
    }
}
