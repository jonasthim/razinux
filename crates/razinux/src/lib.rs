#![forbid(unsafe_code)]

pub mod input_worker;
pub mod linux_macro_playback;
pub mod resident_recording;

pub mod wayland_macro_playback;
pub mod xorg_playback;

#[cfg(feature = "x11-text-paste-lab")]
pub mod x11_text_paste;
