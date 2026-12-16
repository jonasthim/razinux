//! Fixed private device process. Native builds admit metadata and getters.
mod client;
mod dpi;
mod host;
mod inventory_client;
mod inventory_transfer;
mod protocol;
mod server;
pub(super) use client::Session;
#[cfg(any(
    feature = "naga-dpi-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "naga-dpi-wired"
))]
pub(crate) use dpi::apply_mouse_dpi;
#[cfg(feature = "naga-lighting-write-lab")]
pub(crate) use dpi::apply_mouse_lighting;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
pub(crate) use dpi::apply_mouse_polling;
#[cfg(feature = "naga-onboard-profile-write-lab")]
pub(crate) use dpi::apply_naga_onboard;
#[cfg(feature = "naga-power-write-lab")]
pub(crate) use dpi::apply_naga_power;
#[cfg(any(
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial"
))]
pub(crate) use dpi::apply_naga_side_button;
#[cfg(feature = "viper-button-write-lab")]
pub(crate) use dpi::apply_viper_button;
#[cfg(feature = "naga-lighting-write-lab")]
pub(crate) use dpi::preview_naga_lighting;
#[cfg(feature = "viper-button-read-lab")]
pub(crate) use dpi::read_viper_buttons;
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
pub(crate) use dpi::run_wheel_lighting_trial;
pub(crate) use dpi::{observe_battery, read_naga_battery};
pub(crate) use dpi::{observe_button_assignments, read_naga_buttons, read_naga_sideplate};
pub(crate) use dpi::{observe_effects, read_naga_effects};
pub(crate) use dpi::{observe_extended_firmware, observe_onboard, read_naga_onboard};
pub(crate) use dpi::{observe_lighting, read_mouse_lighting};
pub(crate) use dpi::{observe_power, read_naga_power};
pub(crate) use dpi::{observe_sensor, read_naga_sensor};
pub(crate) use dpi::{observe_viper_mini, read_mouse_dpi};
pub(crate) use dpi::{read_naga_connections, read_naga_identity, read_naga_receiver_link};
pub(crate) use inventory_client::capture as capture_inventory;
use razinux_platform::naga_slot_one as wired_slot_one;
use std::{io, process::ExitCode};
pub(crate) use wired_slot_one::observe_button_banks;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(super) mod keyboard;
pub(super) fn run(parent: &std::ffi::OsStr) -> ExitCode {
    if razinux_platform::hid::current_user_id() == 0 {
        eprintln!("Device workers must run as the ordinary desktop user");
        return ExitCode::FAILURE;
    }
    let guarded = parent
        .to_str()
        .and_then(|p| p.parse::<u32>().ok())
        .ok_or_else(|| io::Error::other("Invalid expected parent identity"))
        .and_then(razinux_platform::worker_parent::guard);
    if let Err(error) = guarded {
        eprintln!("Device worker parent guard failed: {error}");
        return ExitCode::FAILURE;
    }
    match server::serve(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        host::Hardware::default(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Device worker: {}",
                error.to_string().chars().take(1024).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod inventory_tests;
