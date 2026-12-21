#![forbid(unsafe_code)]

pub mod audio_blackshark_v2;
pub mod audio_mabel;
pub mod audio_nommo;
mod audio_report;
pub mod audio_valkyrie;
pub mod frame25;
pub mod haptic_wheel25;
mod host_lighting;
pub mod keyboard25;
pub mod lighting25;
pub mod mousemat25;
pub mod naga_pro;
pub mod power25;
pub mod profiles25;
pub mod protocol25;

#[cfg(feature = "viper-button-research")]
pub mod viper_buttons;
