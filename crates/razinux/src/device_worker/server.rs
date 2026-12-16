use super::inventory_transfer::Snapshot;
use super::protocol::{Operation, Reply};
use razinux_core::inventory::HidEndpoint;
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{
    Query, RECEIVER_PRODUCT_ID, Response, VIPER_MINI_PRODUCT_ID, WIRED_PRODUCT_ID,
};
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, VERSION},
    wire::{read_message, write_message},
};
use std::time::Instant;
use std::{
    io::{self, Read, Write},
    path::Path,
};
pub(super) trait Driver {
    fn read_dpi(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::DpiObservation, String> {
        Err("DPI observation unavailable".into())
    }
    fn read_lighting(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaLightingObservation, String> {
        Err("Lighting observation unavailable".into())
    }
    fn read_effects(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaEffectsObservation, String> {
        Err("Effect observation unavailable".into())
    }
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    fn wheel_lighting_trial(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::wheel_lighting_trial::Request,
    ) -> razinux_core::ipc::wheel_lighting_trial::Outcome {
        razinux_core::ipc::wheel_lighting_trial::Outcome::BeforeWrite {
            message: "Wheel lighting trial unavailable".into(),
        }
    }

    fn read_sensor(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaSensorObservation, String> {
        Err("Sensor observation unavailable".into())
    }
    fn read_buttons(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaButtonObservation, String> {
        Err("Button observation unavailable".into())
    }
    #[cfg(feature = "viper-button-read-lab")]
    fn read_viper_buttons(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::ViperButtonObservation, String> {
        Err("Viper Mini button observation unavailable".into())
    }
    #[cfg(feature = "viper-button-write-lab")]
    fn apply_viper_button(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: razinux_core::ipc::ViperButtonEdit,
    ) -> razinux_core::ipc::ViperButtonApplyOutcome {
        razinux_core::ipc::ViperButtonApplyOutcome::BeforeWrite {
            message: "Viper Mini button editing unavailable".into(),
        }
    }
    fn read_sideplate(&mut self, _: &super::dpi::Target, _: &Path) -> Result<u8, String> {
        Err("Sideplate observation unavailable".into())
    }
    fn read_receiver_link(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: razinux_core::ipc::NagaReceiverRead,
    ) -> Result<razinux_core::ipc::NagaReceiverObservation, String> {
        Err("Receiver link observation unavailable".into())
    }
    fn read_naga_identity(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaIdentityKey, String> {
        Err("Naga identity observation unavailable".into())
    }
    fn read_naga_connections(
        &mut self,
        _: &super::dpi::Target,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaConnectionObservation, String> {
        Err("Naga connection comparison unavailable".into())
    }
    fn read_battery(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaBatteryObservation, String> {
        Err("Battery observation unavailable".into())
    }
    fn read_power(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaPowerObservation, String> {
        Err("Power observation unavailable".into())
    }
    fn read_onboard(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
    ) -> Result<razinux_core::ipc::NagaOnboardObservation, String> {
        Err("Onboard profile observation unavailable".into())
    }
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    fn keyboard_slot_lab(
        &mut self,
        _: &ControlToken,
        _: &Path,
        _: &razinux_core::ipc::keyboard_slot::Request,
    ) -> Result<razinux_core::ipc::keyboard_slot::Outcome, String> {
        Err("Keyboard slot lab unavailable".into())
    }
    #[cfg(any(
        feature = "naga-dpi-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "naga-dpi-wired"
    ))]
    fn apply_wired_dpi(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::DpiApplyDraft,
    ) -> super::protocol::DpiApplyOutcome {
        super::protocol::DpiApplyOutcome::BeforeWrite {
            message: "DPI Apply unavailable".into(),
        }
    }
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    fn apply_wired_onboard(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::OnboardApplyDraft,
    ) -> razinux_core::ipc::OnboardApplyOutcome {
        razinux_core::ipc::OnboardApplyOutcome::BeforeWrite {
            message: "On-board profile selection unavailable".into(),
        }
    }
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    fn apply_wired_polling(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::PollingApplyDraft,
    ) -> razinux_core::ipc::PollingApplyOutcome {
        razinux_core::ipc::PollingApplyOutcome::BeforeWrite {
            message: "Polling Apply unavailable".into(),
        }
    }
    #[cfg(any(
        feature = "naga-side-button-write-lab",
        feature = "naga-side-button-wired-trial"
    ))]
    fn apply_wired_side_button(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::SideButtonApplyDraft,
    ) -> razinux_core::ipc::SideButtonApplyOutcome {
        razinux_core::ipc::SideButtonApplyOutcome::BeforeWrite {
            message: "Side-button Apply unavailable".into(),
        }
    }
    #[cfg(feature = "naga-power-write-lab")]
    fn apply_wired_power(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::PowerApplyDraft,
    ) -> razinux_core::ipc::PowerApplyOutcome {
        razinux_core::ipc::PowerApplyOutcome::BeforeWrite {
            message: "Power Apply unavailable".into(),
        }
    }
    #[cfg(feature = "naga-lighting-write-lab")]
    fn apply_lighting(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: &razinux_core::ipc::LightingApplyDraft,
    ) -> razinux_core::ipc::LightingApplyOutcome {
        razinux_core::ipc::LightingApplyOutcome::BeforeWrite {
            message: "Lighting Apply unavailable".into(),
        }
    }
    #[cfg(feature = "naga-lighting-write-lab")]
    fn preview_wired_lighting(
        &mut self,
        _: &super::dpi::Target,
        _: &Path,
        _: razinux_core::ipc::LightingPreviewEffect,
    ) -> razinux_core::ipc::LightingPreviewOutcome {
        razinux_core::ipc::LightingPreviewOutcome::BeforeWrite {
            message: "Lighting preview unavailable".into(),
        }
    }

    fn inventory(&mut self) -> Result<Vec<HidEndpoint>, String> {
        Err("Metadata discovery unavailable".into())
    }
    fn parent_state(&self) -> Result<(u32, bool), String> {
        Ok((0, false))
    }
    fn open(&mut self, expected: &ControlToken, runtime: &Path) -> Result<(), String>;
    fn query(&mut self, query: Query) -> Result<Response, String>;
}
pub(super) fn serve(
    input: &mut impl Read,
    output: &mut impl Write,
    mut driver: impl Driver,
) -> io::Result<()> {
    let mut previous = 0u64;
    let mut opened = false;
    let mut inventory_used = false;
    let mut inventory: Option<Snapshot> = None;
    while let Some(message) = read_message::<Message>(input)
        .map_err(|e| io::Error::other(format!("Invalid worker request: {e:?}")))?
    {
        if message.version != VERSION
            || Some(message.id) != previous.checked_add(1)
            || message.bytes.len() > MAX_BODY
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid device worker request identity or size",
            ));
        }
        previous = message.id;
        let mut finished_one_shot = false;
        let result: Result<Reply, String> = (|| {
            let operation: Operation = serde_json::from_slice(&message.bytes)
                .map_err(|e| format!("Invalid device worker operation: {e}"))?;
            match operation {
                Operation::ReadDpi { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid DPI worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Dpi {
                        observation: driver.read_dpi(&target, &runtime)?,
                    })
                }
                Operation::ReadLighting { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid lighting worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Lighting {
                        observation: driver.read_lighting(&target, &runtime)?,
                    })
                }
                Operation::ReadEffects { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid effects worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Effects {
                        observation: driver.read_effects(&target, &runtime)?,
                    })
                }
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                Operation::WheelLightingTrial {
                    target,
                    runtime,
                    request,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid wheel lighting worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::WheelLightingTrial {
                        outcome: driver.wheel_lighting_trial(&target, &runtime, &request),
                    })
                }
                Operation::ReadSensor { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid sensor worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Sensor {
                        observation: driver.read_sensor(&target, &runtime)?,
                    })
                }
                Operation::ReadButtons { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid button worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    let observation = driver.read_buttons(&target, &runtime)?;
                    Ok(Reply::Buttons {
                        sideplate_status: observation.sideplate_status,
                        samples: observation.samples.into_iter().map(Into::into).collect(),
                        bank_verified: observation.bank_verified,
                        wheel_banks: observation.wheel_banks,
                        profile_button_rows: observation.profile_button_rows,
                    })
                }
                #[cfg(feature = "viper-button-read-lab")]
                Operation::ReadViperButtons { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid Viper Mini button worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::ViperButtons {
                        observation: driver.read_viper_buttons(&target, &runtime)?,
                    })
                }
                #[cfg(feature = "viper-button-write-lab")]
                Operation::ApplyViperButton {
                    target,
                    runtime,
                    edit,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid Viper Mini button worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::ViperButtonApplied {
                        outcome: driver.apply_viper_button(&target, &runtime, edit),
                    })
                }
                Operation::ReadSideplate { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid sideplate worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Sideplate {
                        status: driver.read_sideplate(&target, &runtime)?,
                    })
                }
                Operation::ReadReceiverLink {
                    target,
                    runtime,
                    read,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid receiver worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::ReceiverLink {
                        observation: driver.read_receiver_link(&target, &runtime, read)?,
                    })
                }
                Operation::ReadNagaIdentity { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid Naga identity worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::NagaIdentity {
                        key: driver.read_naga_identity(&target, &runtime)?,
                    })
                }
                Operation::ReadNagaConnections {
                    wired,
                    receiver,
                    runtime,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid connection comparison worker role or runtime directory".into(),
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::NagaConnections {
                        observation: driver.read_naga_connections(&wired, &receiver, &runtime)?,
                    })
                }
                Operation::ReadBattery { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid battery worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Battery {
                        observation: driver.read_battery(&target, &runtime)?,
                    })
                }
                Operation::ReadPower { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid power worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::Power {
                        observation: driver.read_power(&target, &runtime)?,
                    })
                }
                Operation::ReadOnboard { target, runtime } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid onboard profile worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::Onboard {
                        observation: driver.read_onboard(&target, &runtime)?,
                    })
                }
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                Operation::KeyboardSlotLab {
                    expected,
                    runtime,
                    request,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid keyboard slot worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::KeyboardSlotLab {
                        outcome: driver.keyboard_slot_lab(&expected, &runtime, &request)?,
                    })
                }
                #[cfg(any(
                    feature = "naga-dpi-write-lab",
                    feature = "viper-dpi-write-lab",
                    feature = "naga-dpi-wired"
                ))]
                Operation::ApplyWiredDpi {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid DPI worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::DpiApplied {
                        outcome: driver.apply_wired_dpi(&target, &runtime, &draft),
                    })
                }
                #[cfg(feature = "naga-onboard-profile-write-lab")]
                Operation::ApplyWiredOnboard {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid on-board profile worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::OnboardApplied {
                        outcome: driver.apply_wired_onboard(&target, &runtime, &draft),
                    })
                }
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                Operation::ApplyWiredPolling {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid polling worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::PollingApplied {
                        outcome: driver.apply_wired_polling(&target, &runtime, &draft),
                    })
                }
                #[cfg(any(
                    feature = "naga-side-button-write-lab",
                    feature = "naga-side-button-wired-trial"
                ))]
                Operation::ApplyWiredSideButton {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid power worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::SideButtonApplied {
                        outcome: driver.apply_wired_side_button(&target, &runtime, &draft),
                    })
                }
                #[cfg(feature = "naga-power-write-lab")]
                Operation::ApplyWiredPower {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid power worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::PowerApplied {
                        outcome: driver.apply_wired_power(&target, &runtime, &draft),
                    })
                }
                #[cfg(feature = "naga-lighting-write-lab")]
                Operation::ApplyLighting {
                    target,
                    runtime,
                    draft,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err("Invalid lighting worker role or runtime directory".into());
                    }
                    finished_one_shot = true;
                    Ok(Reply::LightingApplied {
                        outcome: driver.apply_lighting(&target, &runtime, &draft),
                    })
                }
                #[cfg(feature = "naga-lighting-write-lab")]
                Operation::PreviewWiredLighting {
                    target,
                    runtime,
                    effect,
                } => {
                    if opened || inventory_used || !runtime.is_absolute() {
                        return Err(
                            "Invalid lighting preview worker role or runtime directory".into()
                        );
                    }
                    finished_one_shot = true;
                    Ok(Reply::LightingPreviewed {
                        outcome: driver.preview_wired_lighting(&target, &runtime, effect),
                    })
                }
                Operation::InventoryBegin {} => {
                    if opened || inventory_used {
                        return Err("Worker role already selected".into());
                    }
                    inventory_used = true;
                    let endpoints = driver.inventory()?;
                    let captured = Snapshot::new(&endpoints, Instant::now())?;
                    let (snapshot, length) = captured.identity();
                    inventory = Some(captured);
                    Ok(Reply::InventoryStarted { snapshot, length })
                }
                Operation::InventoryRead { snapshot, offset } => {
                    let (reply, done) = inventory
                        .as_mut()
                        .ok_or("No active metadata snapshot")?
                        .read(snapshot, offset, Instant::now())?;
                    if done {
                        inventory = None;
                        finished_one_shot = true;
                    }
                    Ok(reply)
                }
                Operation::Hello {} => {
                    let (parent_pid, termination_guard) = driver.parent_state()?;
                    Ok(Reply::Hello {
                        parent_pid,
                        termination_guard,
                    })
                }
                Operation::Open { expected, runtime } => {
                    if opened || inventory_used {
                        return Err("Getter worker is already initialised".into());
                    }
                    if !runtime.is_absolute()
                        || !matches!(
                            expected.product_id,
                            WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID | VIPER_MINI_PRODUCT_ID
                        )
                    {
                        return Err("Invalid device control selection or runtime path".into());
                    }
                    driver.open(&expected, &runtime)?;
                    opened = true;
                    Ok(Reply::Ready {})
                }
                Operation::Query { query } => {
                    if !opened {
                        return Err("Getter worker has not been initialised".into());
                    }
                    let value = driver.query(query)?;
                    if !query.matches_response(&value) {
                        return Err("Device driver returned a mismatched getter response".into());
                    }
                    Ok(Reply::Data { value })
                }
            }
        })();
        let stop = result.is_err() || finished_one_shot;
        let reply = result.unwrap_or_else(|message| Reply::Failed {
            message: message.chars().take(256).collect(),
        });
        let bytes = serde_json::to_vec(&reply).map_err(io::Error::other)?;
        if bytes.len() > MAX_BODY {
            return Err(io::Error::other("Worker reply body exceeds limit"));
        }
        write_message(
            output,
            &Message {
                version: VERSION,
                id: message.id,
                bytes,
            },
        )
        .map_err(|e| io::Error::other(format!("Worker reply failed: {e:?}")))?;
        output.flush()?;
        if stop {
            break;
        }
    }
    Ok(())
}
