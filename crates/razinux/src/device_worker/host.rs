use super::server::Driver;
use razinux_platform::hid::{
    ControlToken, DiagnosticSession, discover_naga_controls, discover_viper_mini_controls,
};
use razinux_protocol::naga_pro::{Query, Response, VIPER_MINI_PRODUCT_ID};
use std::path::Path;
#[derive(Default)]
pub(super) struct Hardware {
    session: Option<DiagnosticSession>,
}
impl Driver for Hardware {
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    fn keyboard_slot_lab(
        &mut self,
        expected: &ControlToken,
        runtime: &Path,
        request: &razinux_core::ipc::keyboard_slot::Request,
    ) -> Result<razinux_core::ipc::keyboard_slot::Outcome, String> {
        super::keyboard::execute(expected, runtime, request)
    }

    fn read_dpi(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::DpiObservation, String> {
        target.read(runtime)
    }
    fn read_lighting(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaLightingObservation, String> {
        target.read_lighting(runtime)
    }

    fn read_effects(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaEffectsObservation, String> {
        target.read_effects(runtime)
    }
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    fn wheel_lighting_trial(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        request: &razinux_core::ipc::wheel_lighting_trial::Request,
    ) -> razinux_core::ipc::wheel_lighting_trial::Outcome {
        target.wheel_lighting_trial(runtime, request)
    }
    fn read_sensor(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaSensorObservation, String> {
        target.read_sensor(runtime)
    }

    fn read_buttons(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaButtonObservation, String> {
        target.read_buttons(runtime)
    }
    #[cfg(feature = "viper-button-read-lab")]
    fn read_viper_buttons(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::ViperButtonObservation, String> {
        target.read_viper_buttons(runtime)
    }
    #[cfg(feature = "viper-button-write-lab")]
    fn apply_viper_button(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        edit: razinux_core::ipc::ViperButtonEdit,
    ) -> razinux_core::ipc::ViperButtonApplyOutcome {
        target.apply_viper_button(runtime, edit)
    }

    fn read_sideplate(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<u8, String> {
        target.read_sideplate(runtime)
    }
    fn read_receiver_link(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        read: razinux_core::ipc::NagaReceiverRead,
    ) -> Result<razinux_core::ipc::NagaReceiverObservation, String> {
        target.read_receiver_link(runtime, read)
    }
    fn read_naga_identity(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaIdentityKey, String> {
        target.read_naga_identity(runtime)
    }
    fn read_naga_connections(
        &mut self,
        wired: &super::dpi::Target,
        receiver: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaConnectionObservation, String> {
        receiver.compare_naga_connections(wired, runtime)
    }
    fn read_battery(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaBatteryObservation, String> {
        target.read_battery(runtime)
    }
    fn read_power(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaPowerObservation, String> {
        target.read_power(runtime)
    }
    fn read_onboard(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
    ) -> Result<razinux_core::ipc::NagaOnboardObservation, String> {
        target.read_onboard(runtime)
    }
    #[cfg(any(
        feature = "naga-dpi-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "naga-dpi-wired"
    ))]
    fn apply_wired_dpi(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::DpiApplyDraft,
    ) -> super::protocol::DpiApplyOutcome {
        target.apply_wired(runtime, draft)
    }
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    fn apply_wired_onboard(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::OnboardApplyDraft,
    ) -> razinux_core::ipc::OnboardApplyOutcome {
        target.apply_wired_onboard(runtime, draft)
    }
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    fn apply_wired_polling(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::PollingApplyDraft,
    ) -> razinux_core::ipc::PollingApplyOutcome {
        target.apply_wired_polling(runtime, draft)
    }
    #[cfg(any(
        feature = "naga-side-button-write-lab",
        feature = "naga-side-button-wired-trial"
    ))]
    fn apply_wired_side_button(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::SideButtonApplyDraft,
    ) -> razinux_core::ipc::SideButtonApplyOutcome {
        target.apply_wired_side_button(runtime, draft)
    }
    #[cfg(feature = "naga-power-write-lab")]
    fn apply_wired_power(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::PowerApplyDraft,
    ) -> razinux_core::ipc::PowerApplyOutcome {
        target.apply_wired_power(runtime, draft)
    }
    #[cfg(feature = "naga-lighting-write-lab")]
    fn apply_lighting(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        draft: &razinux_core::ipc::LightingApplyDraft,
    ) -> razinux_core::ipc::LightingApplyOutcome {
        target.apply_lighting(runtime, draft)
    }
    #[cfg(feature = "naga-lighting-write-lab")]
    fn preview_wired_lighting(
        &mut self,
        target: &super::dpi::Target,
        runtime: &Path,
        effect: razinux_core::ipc::LightingPreviewEffect,
    ) -> razinux_core::ipc::LightingPreviewOutcome {
        target.preview_wired_lighting(runtime, effect)
    }

    fn inventory(&mut self) -> Result<Vec<razinux_core::inventory::HidEndpoint>, String> {
        let entries = razinux_platform::hid::discover_razer_hid()
            .map_err(|e| format!("HID metadata discovery failed: {e}"))?;
        map_inventory(entries)
    }
    fn parent_state(&self) -> Result<(u32, bool), String> {
        razinux_platform::worker_parent::state().map_err(|e| e.to_string())
    }
    fn open(&mut self, expected: &ControlToken, runtime: &Path) -> Result<(), String> {
        if razinux_platform::hid::current_user_id() == 0 {
            return Err("Device workers must run as the ordinary desktop user".into());
        }
        let candidates = if expected.product_id == VIPER_MINI_PRODUCT_ID {
            discover_viper_mini_controls()
        } else {
            discover_naga_controls()
        }
        .map_err(|e| format!("Cannot rediscover control interface: {e}"))?;
        let candidate = candidates
            .iter()
            .find(|c| c.token() == *expected)
            .ok_or("Selected interface generation changed; rediscover before opening")?;
        self.session = Some(
            DiagnosticSession::open(candidate, runtime)
                .map_err(|e| format!("Cannot open selected control interface: {e:?}"))?,
        );
        Ok(())
    }
    fn query(&mut self, query: Query) -> Result<Response, String> {
        self.session
            .as_mut()
            .ok_or("Device session is not open")?
            .query(query)
            .map_err(|e| format!("Getter failed: {e:?}"))
    }
}

// The only platform -> private inventory conversion; no device IO is performed.
pub(super) fn map_inventory(
    entries: Vec<razinux_platform::hid::HidEntry>,
) -> Result<Vec<razinux_core::inventory::HidEndpoint>, String> {
    use razinux_core::inventory::{
        HidAssociation, HidEndpoint, HidTransport, UsbConnectionId, UsbGeneration, UsbParent,
        validate_endpoints,
    };
    use razinux_platform::hid::HidBus;
    use std::{collections::HashMap, os::unix::ffi::OsStrExt};
    let mut handles = HashMap::new();
    let endpoints: Vec<_> = entries
        .into_iter()
        .map(|e| {
            let association = e.usb_parent.map_or(HidAssociation::Unresolved, |observed| {
                let generation = UsbGeneration {
                    sysfs_path: observed.sysfs_path.as_os_str().as_bytes().to_vec(),
                    device: observed.device,
                    inode: observed.inode,
                    changed: observed.changed,
                    changed_ns: observed.changed_ns,
                };
                let handle = *handles
                    .entry(generation.clone())
                    .or_insert_with(UsbConnectionId::new_v4);
                HidAssociation::Usb {
                    handle,
                    parent: UsbParent {
                        generation,
                        vendor_id: observed.vendor_id,
                        product_id: observed.product_id,
                        product: observed.product,
                    },
                }
            });
            HidEndpoint {
                association,
                path: e.path.as_bytes().to_vec(),
                vendor_id: e.vendor_id,
                product_id: e.product_id,
                interface: e.interface,
                product: e.product,
                transport: match e.bus {
                    HidBus::Usb => HidTransport::Usb,
                    HidBus::Bluetooth => HidTransport::Bluetooth,
                    HidBus::I2c => HidTransport::I2c,
                    HidBus::Spi => HidTransport::Spi,
                    HidBus::Unknown => HidTransport::Unknown,
                },
            }
        })
        .collect();
    validate_endpoints(&endpoints).map_err(|e| e.to_string())?;
    Ok(endpoints)
}
