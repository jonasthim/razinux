use razinux_protocol::naga_pro::{Query, Response, lighting::WIRED_SLOT_ONE_CONTEXT};

/// Checks the measured wired operating context on both sides of a getter batch.
pub(crate) fn observe<T, F>(
    subject: &str,
    mut query_device: F,
    read: impl FnOnce(&mut F) -> Result<T, String>,
) -> Result<T, String>
where
    F: FnMut(Query) -> Result<Response, String>,
{
    if query_device(Query::FirmwareVersion {})? != (Response::Firmware { major: 2, minor: 1 }) {
        return Err(format!(
            "{subject} observation requires measured firmware 2.1"
        ));
    }
    for (query, expected) in &WIRED_SLOT_ONE_CONTEXT {
        if query_device(*query)? != *expected {
            return Err(format!(
                "{subject} scope does not match the measured {query:?}"
            ));
        }
    }
    let observation = read(&mut query_device)?;
    for (query, expected) in WIRED_SLOT_ONE_CONTEXT {
        if query_device(query)? != expected {
            return Err(format!("{subject} scope changed during {query:?}"));
        }
    }
    Ok(observation)
}
