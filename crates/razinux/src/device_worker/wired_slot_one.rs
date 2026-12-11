use razinux_protocol::naga_pro::{Query, Response, lighting::WIRED_SLOT_ONE_CONTEXT};

/// Checks the measured slot-one operating context on both sides of a getter batch.
pub(crate) fn observe<T, F>(
    subject: &str,
    query_device: F,
    read: impl FnOnce(&mut F) -> Result<T, String>,
) -> Result<T, String>
where
    F: FnMut(Query) -> Result<Response, String>,
{
    observe_with_sideplates(subject, query_device, &[4], |device, _| read(device))
}

pub(crate) fn observe_with_sideplates<T, F>(
    subject: &str,
    query_device: F,
    supported: &[u8],
    read: impl FnOnce(&mut F, u8) -> Result<T, String>,
) -> Result<T, String>
where
    F: FnMut(Query) -> Result<Response, String>,
{
    observe_slot_one_context(subject, query_device, |device, status| {
        if !supported.contains(&status) {
            return Err(format!(
                "{subject} is not mapped for sideplate status {status}"
            ));
        }
        read(device, status)
    })
}

pub(super) fn observe_slot_one_context<T, F>(
    subject: &str,
    mut query_device: F,
    read: impl FnOnce(&mut F, u8) -> Result<T, String>,
) -> Result<T, String>
where
    F: FnMut(Query) -> Result<Response, String>,
{
    if query_device(Query::FirmwareVersion {})? != (Response::Firmware { major: 2, minor: 1 }) {
        return Err(format!(
            "{subject} observation requires measured firmware 2.1"
        ));
    }
    let [mode, profile, sideplate] = WIRED_SLOT_ONE_CONTEXT;
    for (query, expected) in [mode.clone(), profile.clone()] {
        if query_device(query)? != expected {
            return Err(format!(
                "{subject} scope does not match the measured {query:?}"
            ));
        }
    }
    let (sideplate_query, _) = sideplate;
    let Response::Sideplate { status } = query_device(sideplate_query)? else {
        return Err(format!(
            "{subject} returned an unexpected sideplate response"
        ));
    };

    let observation = read(&mut query_device, status)?;
    for (query, expected) in [
        mode,
        profile,
        (sideplate_query, Response::Sideplate { status }),
    ] {
        if query_device(query)? != expected {
            return Err(format!("{subject} scope changed during {query:?}"));
        }
    }
    Ok(observation)
}
