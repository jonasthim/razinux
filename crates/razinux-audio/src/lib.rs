//! Playback audio processing with explicit reference and stream formats.
//!
//! The BlackShark EQ is a fixed-curve processor for a verified headphone configuration.
//! The Leviathan dialogue-enhancement filter is independently validated against the two native drivers.
//! Build a processor before starting playback and keep a separate instance per channel.
mod blackshark;
#[cfg(target_os = "linux")]
mod ladspa;
mod leviathan;

pub use blackshark::{BlackSharkEq, BlackSharkEqConfig, EqError, GAINS, SAMPLE_RATE};

pub use leviathan::{DialogEnhanceError, LeviathanDialogEnhance};
