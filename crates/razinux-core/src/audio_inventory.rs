//! Observed playback targets. A serial is only meaningful in its graph.
use crate::inventory::UsbParent;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybackObservation {
    pub graph_cookie: u32,
    pub sinks: Vec<PlaybackSink>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybackSink {
    pub serial: u64,
    pub node_name: String,
    pub stereo: bool,
    pub usb: Option<UsbPlaybackParent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsbPlaybackParent {
    pub alsa_card: u32,
    pub pipewire_device_serial: u64,
    pub parent: UsbParent,
}

impl PlaybackObservation {
    pub fn is_valid(&self) -> bool {
        let mut serials = BTreeSet::new();
        self.sinks.iter().all(|sink| {
            sink.serial != 0
                && serials.insert(sink.serial)
                && !sink.node_name.is_empty()
                && sink.node_name.len() <= 1024
                && !sink.node_name.contains('\0')
                && sink
                    .usb
                    .as_ref()
                    .is_none_or(|usb| usb.pipewire_device_serial != 0 && usb.parent.is_valid())
        })
    }
}
