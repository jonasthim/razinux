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

/// USB interface products covered by the pinned BlackShark playback EQ drivers.
/// See `docs/research/blackshark-v2-pro-audio.md`.
pub fn supports_usb_playback_equalizer(parent: &UsbParent) -> bool {
    matches!(
        (parent.vendor_id, parent.product_id),
        (0x1532, 0x0528 | 0x0555)
    ) && parent.is_valid()
}

/// USB products covered by the measured Leviathan V2 stereo processing path.
pub fn supports_usb_leviathan_stereo(parent: &UsbParent) -> bool {
    matches!(
        (parent.vendor_id, parent.product_id),
        (0x1532, 0x0532 | 0x05a3)
    ) && parent.is_valid()
}

impl PlaybackObservation {
    /// A graph-local stereo sink must still belong to the selected USB generation.
    /// Product labels are display metadata and do not identify a USB connection.
    pub fn contains_usb_equalizer_target(
        &self,
        parent: &UsbParent,
        graph_cookie: u32,
        serial: u64,
    ) -> bool {
        supports_usb_playback_equalizer(parent)
            && self.contains_usb_target(parent, graph_cookie, serial)
    }

    pub fn contains_usb_leviathan_target(
        &self,
        parent: &UsbParent,
        graph_cookie: u32,
        serial: u64,
    ) -> bool {
        supports_usb_leviathan_stereo(parent)
            && self.contains_usb_target(parent, graph_cookie, serial)
    }

    fn contains_usb_target(&self, parent: &UsbParent, graph_cookie: u32, serial: u64) -> bool {
        self.graph_cookie == graph_cookie
            && self.sinks.iter().any(|sink| {
                sink.serial == serial
                    && sink.stereo
                    && sink.usb.as_ref().is_some_and(|usb| {
                        usb.parent.vendor_id == parent.vendor_id
                            && usb.parent.product_id == parent.product_id
                            && usb.parent.generation == parent.generation
                    })
            })
    }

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
