use razinux_protocol::naga_pro::{
    AssignmentLayer, ButtonBankPage, ButtonBankRow, NagaButton, Query, Response,
    lighting::WIRED_SLOT_ONE_CONTEXT,
};
use std::collections::HashSet;

pub(crate) fn observe_button_banks(
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<[Vec<ButtonBankRow>; 2], String> {
    let subject = "Button bank";
    observe(subject, query_device, |device| {
        let firmware = Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        };
        if device(Query::ExtendedFirmwareVersion {})? != firmware {
            return Err("Button bank reads require measured firmware 2.1.0.0".into());
        }

        let button = NagaButton::Side6;
        let layers = [AssignmentLayer::Normal, AssignmentLayer::Hypershift];
        let query_button = |layer| Query::SlotOneButtonAssignment { button, layer };
        let before = [
            device(query_button(layers[0]))?,
            device(query_button(layers[1]))?,
        ];
        let mut banks = [Vec::new(), Vec::new()];
        for page in ButtonBankPage::ALL {
            for (layer, bank) in layers.into_iter().zip(&mut banks) {
                let query = Query::SlotOneButtonBankPage { layer, page };
                let response = device(query)?;
                if !query.matches_response(&response) {
                    return Err("Unexpected button bank page".into());
                }
                let Response::SlotOneButtonBankPage { rows, .. } = response else {
                    return Err("Unexpected button bank response".into());
                };
                bank.extend(rows);
            }
        }
        let mut selectors = HashSet::with_capacity(banks[0].len());
        if banks[0].len() != banks[1].len()
            || banks[0].iter().zip(&banks[1]).any(|(normal, alternate)| {
                normal.selector != alternate.selector || !selectors.insert(normal.selector)
            })
        {
            return Err("Button banks do not contain the same unique selectors".into());
        }

        for ((layer, bank), before) in layers.into_iter().zip(&banks).zip(before) {
            let query = query_button(layer);
            if !query.matches_response(&before) || device(query)? != before {
                return Err("Side button 6 changed during button bank readback".into());
            }
            let Response::SlotOneButtonAssignment { report, .. } = before else {
                return Err("Unexpected side button 6 response".into());
            };
            if !bank.iter().any(|row| {
                row.selector == button.selector()
                    && row.function_id == report.function_id
                    && row.data_size == report.data_size
                    && row.data == report.data
            }) {
                return Err("Button bank and individual assignment readback disagree".into());
            }
        }
        if device(Query::ExtendedFirmwareVersion {})? != firmware {
            return Err("Firmware observation changed during button bank readback".into());
        }
        Ok(banks)
    })
}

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
