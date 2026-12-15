#![forbid(unsafe_code)]

pub mod discovery;
#[cfg(feature = "desktop-foreground")]
pub mod foreground;
pub mod hid;
#[cfg(feature = "desktop-foreground")]
pub mod kwin_foreground;
pub mod naga_slot_one;
pub mod session_lock;
pub mod transport25;
#[cfg(feature = "desktop-foreground")]
mod x11_foreground;
#[cfg(feature = "desktop-foreground")]
pub mod x11_window_picker;

pub mod worker_parent;

pub mod input_capture;
pub mod input_output;
pub mod input_sources;
pub mod playback_endpoints;
