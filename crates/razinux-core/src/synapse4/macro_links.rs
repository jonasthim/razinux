use super::{Record, Synapse4File, naga::invalid};
use crate::workspace::MacroBindingPlayback;
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    num::NonZeroU32,
};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MacroGroup {
    guid: Uuid,
    macro_playback_option: PlaybackOption,
}

#[derive(Deserialize)]
enum PlaybackOption {
    Once,
    NTimes,
    ContinuousHeld,
    ContinuousToggle,
    Sequence,
    Queue,
    PhasedMacro,
    Phased,
}

pub(super) fn decode_group(
    group: &Value,
    read_count: impl FnOnce(&Value) -> Option<NonZeroU32>,
) -> io::Result<(Uuid, MacroBindingPlayback)> {
    use MacroBindingPlayback as Playback;
    let MacroGroup {
        guid,
        macro_playback_option,
    } = MacroGroup::deserialize(group)?;
    if guid.is_nil() {
        return Err(invalid("A linked macro has an empty GUID"));
    }
    let playback = match macro_playback_option {
        PlaybackOption::Once => Playback::Once,
        PlaybackOption::NTimes => Playback::Repeat(
            read_count(&group["repeatCount"])
                .ok_or_else(|| invalid("A repeated macro needs a positive repeat count"))?,
        ),
        PlaybackOption::ContinuousHeld => Playback::WhileHeld,
        PlaybackOption::ContinuousToggle => Playback::Toggle,
        PlaybackOption::Sequence => Playback::Sequence,
        PlaybackOption::Queue => Playback::Queue,
        PlaybackOption::PhasedMacro => Playback::PhasedMacro,
        PlaybackOption::Phased => Playback::Phased,
    };
    Ok((guid, playback))
}

pub(super) fn numeric_count(count: &Value) -> Option<NonZeroU32> {
    count
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .and_then(NonZeroU32::new)
}

pub(super) fn numeric_or_decimal_count(count: &Value) -> Option<NonZeroU32> {
    numeric_count(count).or_else(|| {
        let text = count.as_str()?;
        if !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text.parse().ok()
    })
}

impl Synapse4File {
    pub(super) fn linked_macro_records(
        &self,
        guids: impl Iterator<Item = Uuid>,
    ) -> BTreeMap<Uuid, io::Result<usize>> {
        let mut pending = guids.collect::<BTreeSet<_>>();
        if pending.is_empty() {
            return BTreeMap::new();
        }
        let mut found = BTreeMap::new();
        for (index, record) in self.macros.iter().enumerate() {
            let Record::Decoded { name, payload, .. } = record else {
                continue;
            };
            let Some(guid) = payload["guid"].as_str().and_then(|id| id.parse().ok()) else {
                continue;
            };
            if pending.remove(&guid) {
                found.insert(guid, Ok(index));
            } else if let Some(Ok(first)) = found.get(&guid)
                && let Record::Decoded {
                    name: first_name,
                    payload: first_payload,
                    ..
                } = &self.macros[*first]
                && (first_name != name || first_payload != payload)
            {
                found.insert(
                    guid,
                    Err(invalid(format!("Conflicting macro records for {guid}"))),
                );
            }
        }
        found.extend(pending.into_iter().map(|guid| {
            (
                guid,
                Err(invalid(format!("No decoded macro record for {guid}"))),
            )
        }));
        found
    }
}
