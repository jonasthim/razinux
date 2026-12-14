use super::{DeviceReadout, status};
use razinux_protocol::naga_pro::{Query, Response, WIRED_PRODUCT_ID};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    io::Write,
    process::ExitCode,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const INTERVAL: Duration = Duration::from_millis(200);
const FIRMWARE: Response = Response::ExtendedFirmware {
    major: 2,
    minor: 1,
    internal: 0,
    reserved: 0,
};
const MODE: Response = Response::DeviceMode {
    mode: 0,
    parameter: 0,
};

pub(crate) fn command(args: &[OsString]) -> ExitCode {
    let pairs = args.chunks_exact(2);
    let mut device = None;
    let mut duration_ms = None;
    if !pairs.remainder().is_empty() {
        return usage();
    }
    for pair in pairs {
        match pair[0].to_str() {
            Some("--device") if device.is_none() => device = Some(pair[1].as_os_str()),
            Some("--duration-ms") if duration_ms.is_none() => {
                duration_ms = pair[1].to_str().and_then(|ms| ms.parse::<u64>().ok());
                if !duration_ms.is_some_and(|ms| (200..=30_000).contains(&ms)) {
                    return usage();
                }
            }
            _ => return usage(),
        }
    }
    status(
        device,
        DeviceReadout::OnboardWatch(Duration::from_millis(duration_ms.unwrap_or(10_000))),
    )
}

fn usage() -> ExitCode {
    eprintln!("Usage: razinux naga-onboard-watch [--device PATH] [--duration-ms 200..30000]");
    ExitCode::from(2)
}

pub(super) fn observe(
    writer: &mut impl Write,
    path: &str,
    duration: Duration,
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<(), String> {
    let baseline = crate::device_worker::observe_onboard(WIRED_PRODUCT_ID, &mut query)?;
    if query(Query::ExtendedFirmwareVersion {})? != FIRMWARE {
        return Err("The wired profile observer requires measured firmware 2.1.0.0".into());
    }
    let started_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_millis();
    let start = Instant::now();
    write_event(
        writer,
        &json!({
            "event": "context",
            "device": path,
            "usb_id": "1532:008f",
            "firmware": [2, 1, 0, 0],
            "device_mode": [0, 0],
            "preflight_profile_id": baseline.active_id,
            "occupied_count": baseline.count,
            "capacity": baseline.capacity,
            "profile_list": baseline.profiles,
            "started_unix_ms": started_unix_ms,
            "duration_ms": duration.as_millis(),
            "sample_pause_ms": INTERVAL.as_millis(),
        }),
    )?;

    let mut next = start;
    let end = start + duration;
    let summary = record_samples(writer, || {
        if next >= end {
            return Ok(None);
        }
        thread::sleep(next.saturating_duration_since(Instant::now()));
        let issued_at = Instant::now();
        if issued_at >= end {
            return Ok(None);
        }
        let started_ms = issued_at.duration_since(start).as_millis();
        let Response::ActiveProfile { profile_id } = query(Query::ActiveProfile {})? else {
            return Err("Unexpected active profile response".into());
        };
        let observed_ms = start.elapsed().as_millis();
        next = Instant::now() + INTERVAL;
        Ok(Some(ProfileSample {
            started_ms,
            observed_ms,
            profile_id,
        }))
    })?;

    let expected = [
        (Query::DeviceMode {}, MODE),
        (Query::ExtendedFirmwareVersion {}, FIRMWARE),
        (
            Query::ProfileCount {},
            Response::ProfileCount {
                count: baseline.count,
            },
        ),
        (
            Query::ProfileList {},
            Response::ProfileList {
                value: baseline.profiles,
            },
        ),
    ];
    for (request, response) in expected {
        if query(request)? != response {
            return Err(format!(
                "Onboard observation context changed at {request:?}"
            ));
        }
    }
    let Response::ProfileCapacity { maximum } = query(Query::ProfileCapacity {})? else {
        return Err("Unexpected profile capacity response".into());
    };
    if Some(maximum) != baseline.capacity {
        return Err("Onboard profile capacity changed during the observation".into());
    }
    write_event(writer, &json!({ "event": "complete", "summary": summary }))
}

struct ProfileSample {
    started_ms: u128,
    observed_ms: u128,
    profile_id: u8,
}

#[derive(Serialize)]
struct WatchSummary {
    samples: usize,
    transitions: usize,
    first_profile_id: u8,
    last_profile_id: u8,
    returned_to_first_id: bool,
}

fn record_samples(
    writer: &mut impl Write,
    mut read: impl FnMut() -> Result<Option<ProfileSample>, String>,
) -> Result<WatchSummary, String> {
    let mut sample = read()?.ok_or("No active profile was observed")?;
    let first_profile_id = sample.profile_id;
    let mut samples = 0;
    let mut transitions = 0;
    loop {
        write_event(
            writer,
            &json!({
                "event": "sample",
                "started_ms": sample.started_ms,
                "observed_ms": sample.observed_ms,
                "profile_id": sample.profile_id,
            }),
        )?;
        samples += 1;
        let Some(next) = read()? else { break };
        transitions += usize::from(sample.profile_id != next.profile_id);
        sample = next;
    }
    Ok(WatchSummary {
        samples,
        transitions,
        first_profile_id,
        last_profile_id: sample.profile_id,
        returned_to_first_id: transitions > 0 && sample.profile_id == first_profile_id,
    })
}

fn write_event(writer: &mut impl Write, value: &Value) -> Result<(), String> {
    serde_json::to_writer(&mut *writer, value).map_err(|error| error.to_string())?;
    writer
        .write_all(b"\n")
        .and_then(|()| writer.flush())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stable_read_and_a_sampled_return_are_distinct_receipts() {
        for (ids, expected_transitions, expected_return) in [
            (&[1, 1, 1][..], 0, false),
            (&[1, 1, 2, 2, 1][..], 2, true),
            (&[1, 3][..], 1, false),
        ] {
            let mut rows = ids
                .iter()
                .enumerate()
                .map(|(index, &profile_id)| ProfileSample {
                    started_ms: index as u128 * 200,
                    observed_ms: index as u128 * 200 + 39,
                    profile_id,
                });
            let mut output = Vec::new();
            let summary = record_samples(&mut output, || Ok(rows.next())).unwrap();
            let received: Vec<serde_json::Value> = std::str::from_utf8(&output)
                .unwrap()
                .lines()
                .map(|row| serde_json::from_str(row).unwrap())
                .collect();
            assert_eq!(received.len(), ids.len());
            for (index, row) in received.iter().enumerate() {
                assert_eq!(row["event"], "sample");
                assert_eq!(row["profile_id"], ids[index]);
                assert_eq!(row["started_ms"], index * 200);
                assert_eq!(row["observed_ms"], index * 200 + 39);
            }
            assert_eq!(summary.samples, ids.len());
            assert_eq!(summary.transitions, expected_transitions);
            assert_eq!(summary.first_profile_id, ids[0]);
            assert_eq!(summary.last_profile_id, *ids.last().unwrap());
            assert_eq!(summary.returned_to_first_id, expected_return);
        }
    }
}
