//! Observed playback targets. A serial is only meaningful in its graph.
use crate::{inventory::UsbParent, workspace::SavedHeadsetModel};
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

/// The playback endpoints observed below a single valid USB parent generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbPlaybackDevice {
    pub parent: UsbParent,
    pub sink_count: usize,
    pub stereo_sinks: usize,
}

/// These model associations come from the explicit USB hardware IDs or USB
/// configuration arguments in the pinned model-specific vendor driver INFs,
/// and verified raw USB catalogue classifications from the background manager.
/// See `docs/research/usb-audio-gear.md`. Saved profiles do not establish
/// authority to write to the physical device.
pub fn saved_usb_audio_model(parent: &UsbParent) -> Option<SavedHeadsetModel> {
    if parent.vendor_id != 0x1532 || !parent.is_valid() {
        return None;
    }
    let model = match parent.product_id {
        0x0528 => SavedHeadsetModel::BlackSharkV2Pro2020,
        0x0555 => SavedHeadsetModel::BlackSharkV2Pro2023,
        0x0565 | 0x056e => SavedHeadsetModel::BlackSharkV2HyperSpeed,
        0x052c => SavedHeadsetModel::KrakenV3Pro,
        0x056b | 0x056c => SavedHeadsetModel::KrakenV4,
        0x0532 => SavedHeadsetModel::LeviathanV2,
        0x05a3 => SavedHeadsetModel::LeviathanV2Variant1443,
        0x0533 => SavedHeadsetModel::KrakenV3HyperSense,
        0x0539 | 0x053a => SavedHeadsetModel::BarracudaPro,
        0x053b | 0x053c => SavedHeadsetModel::Barracuda24,
        0x0549 => SavedHeadsetModel::KrakenV3,
        0x0554 => SavedHeadsetModel::KrakenKittyV2Pro,
        0x055a => SavedHeadsetModel::NommoV2Pro,
        0x055c => SavedHeadsetModel::NommoV2,
        0x055e => SavedHeadsetModel::NommoV2X,
        0x0583 => SavedHeadsetModel::BarracudaPro1411,
        0x0584 => SavedHeadsetModel::Barracuda24Variant1412,
        0x0592 | 0x0593 => SavedHeadsetModel::BarracudaV2Pro,
        0x0574 => SavedHeadsetModel::BarracudaXChroma,
        0x05b2 | 0x05b3 => SavedHeadsetModel::BarracudaV2X,
        _ => return None,
    };
    Some(model)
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
    /// Group all observed Razer USB playback endpoints by their actual parent.
    /// Multiple PCM sinks on one USB connection remain one Gear device.
    pub fn razer_usb_devices(&self) -> Vec<UsbPlaybackDevice> {
        if !self.is_valid() {
            return Vec::new();
        }
        let mut devices: Vec<UsbPlaybackDevice> = Vec::new();
        for sink in &self.sinks {
            let Some(usb) = sink
                .usb
                .as_ref()
                .filter(|usb| usb.parent.vendor_id == 0x1532)
            else {
                continue;
            };
            if let Some(device) = devices
                .iter_mut()
                .find(|device| device.parent.same_connection(&usb.parent))
            {
                device.sink_count += 1;
                device.stereo_sinks += usize::from(sink.stereo);
            } else {
                devices.push(UsbPlaybackDevice {
                    parent: usb.parent.clone(),
                    sink_count: 1,
                    stereo_sinks: usize::from(sink.stereo),
                });
            }
        }
        devices.sort_by(|left, right| {
            left.parent
                .generation
                .sysfs_path
                .cmp(&right.parent.generation.sysfs_path)
        });
        devices
    }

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
                    && sink
                        .usb
                        .as_ref()
                        .is_some_and(|usb| usb.parent.same_connection(parent))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::UsbGeneration;

    fn usb_sink(serial: u64, inode: u64, vendor: u16, product: u16, stereo: bool) -> PlaybackSink {
        PlaybackSink {
            serial,
            node_name: format!("fixture-sink-{serial}"),
            stereo,
            usb: Some(UsbPlaybackParent {
                alsa_card: inode as u32,
                pipewire_device_serial: inode + 100,
                parent: UsbParent {
                    generation: UsbGeneration {
                        sysfs_path: format!("/sys/devices/testing/usb6/6-{inode}").into_bytes(),
                        device: 23,
                        inode,
                        changed: 100,
                        changed_ns: 7,
                    },
                    vendor_id: vendor,
                    product_id: product,
                    product: Some(format!("USB label {serial}")),
                },
            }),
        }
    }

    #[test]
    fn grouping_uses_usb_generation_and_filters_other_vendors() {
        let observed = PlaybackObservation {
            graph_cookie: 8,
            sinks: vec![
                usb_sink(10, 1, 0x1532, 0x0532, true),
                usb_sink(11, 1, 0x1532, 0x0532, false),
                usb_sink(12, 2, 0x1532, 0x0532, true),
                usb_sink(13, 3, 0x1532, 0xffff, false),
                usb_sink(14, 4, 0x046d, 0x0532, true),
                PlaybackSink {
                    serial: 15,
                    node_name: "Unbound sink".into(),
                    stereo: true,
                    usb: None,
                },
            ],
        };
        let devices = observed.razer_usb_devices();
        assert_eq!(devices.len(), 3);
        assert_eq!((devices[0].sink_count, devices[0].stereo_sinks), (2, 1));
        assert_eq!((devices[1].sink_count, devices[1].stereo_sinks), (1, 1));
        assert!(!devices[0].parent.same_connection(&devices[1].parent));
        assert_eq!(
            saved_usb_audio_model(&devices[0].parent),
            Some(SavedHeadsetModel::LeviathanV2)
        );
        assert_eq!(saved_usb_audio_model(&devices[2].parent), None);
        assert!(saved_usb_audio_model(&observed.sinks[4].usb.as_ref().unwrap().parent).is_none());
        let mut malformed = observed;
        malformed.sinks[1].serial = malformed.sinks[0].serial;
        assert!(malformed.razer_usb_devices().is_empty());
    }

    #[test]
    fn recovered_driver_and_catalogue_usb_ids_select_stock_models() {
        for (product, model) in [
            (0x0528, SavedHeadsetModel::BlackSharkV2Pro2020),
            (0x0555, SavedHeadsetModel::BlackSharkV2Pro2023),
            (0x0565, SavedHeadsetModel::BlackSharkV2HyperSpeed),
            (0x056e, SavedHeadsetModel::BlackSharkV2HyperSpeed),
            (0x052c, SavedHeadsetModel::KrakenV3Pro),
            (0x056b, SavedHeadsetModel::KrakenV4),
            (0x056c, SavedHeadsetModel::KrakenV4),
            (0x0532, SavedHeadsetModel::LeviathanV2),
            (0x05a3, SavedHeadsetModel::LeviathanV2Variant1443),
            (0x0533, SavedHeadsetModel::KrakenV3HyperSense),
            (0x0539, SavedHeadsetModel::BarracudaPro),
            (0x053a, SavedHeadsetModel::BarracudaPro),
            (0x053b, SavedHeadsetModel::Barracuda24),
            (0x053c, SavedHeadsetModel::Barracuda24),
            (0x0549, SavedHeadsetModel::KrakenV3),
            (0x0554, SavedHeadsetModel::KrakenKittyV2Pro),
            (0x055a, SavedHeadsetModel::NommoV2Pro),
            (0x055c, SavedHeadsetModel::NommoV2),
            (0x055e, SavedHeadsetModel::NommoV2X),
            (0x0583, SavedHeadsetModel::BarracudaPro1411),
            (0x0584, SavedHeadsetModel::Barracuda24Variant1412),
            (0x0592, SavedHeadsetModel::BarracudaV2Pro),
            (0x0593, SavedHeadsetModel::BarracudaV2Pro),
            (0x0574, SavedHeadsetModel::BarracudaXChroma),
            (0x05b2, SavedHeadsetModel::BarracudaV2X),
            (0x05b3, SavedHeadsetModel::BarracudaV2X),
        ] {
            let parent = usb_sink(10, 1, 0x1532, product, true).usb.unwrap().parent;
            assert_eq!(saved_usb_audio_model(&parent), Some(model));
            assert!(SavedHeadsetModel::measured_stock_models().any(|candidate| candidate == model));
        }
        // A stock application catalogue ID is not in itself a physical USB mapping.
        for product in [0x052d, 0x0573, 0xffff] {
            let unknown = usb_sink(10, 1, 0x1532, product, true).usb.unwrap().parent;
            assert!(saved_usb_audio_model(&unknown).is_none());
        }
    }
}
