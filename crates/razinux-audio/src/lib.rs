//! Playback audio processing with explicit reference and stream formats.
//!
//! The BlackShark EQ is a fixed-curve processor for a verified headphone configuration.
//! The Leviathan dialogue-enhancement filter is independently validated against the two native drivers.
//! Build a processor before starting playback and keep a separate instance per channel.
mod equalizer;
#[cfg(target_os = "linux")]
mod ladspa;
mod leviathan;
mod leviathan_reference;

pub use equalizer::{
    BlackSharkEq, BlackSharkEqConfig, EqError, GAINS, LeviathanEqConfig, SAMPLE_RATE,
};

pub use leviathan::{
    DialogEnhanceError, LEVIATHAN_STEREO_LATENCY_FRAMES, LEVIATHAN_STEREO_SAMPLE_RATE,
    LeviathanDialogEnhance, LeviathanStereoProcessor,
};

pub use leviathan_reference::{
    LEVIATHAN_REFERENCE_SOURCE_LIMIT, ReferenceImportError, import_leviathan_reference,
};
