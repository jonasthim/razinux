#![forbid(unsafe_code)]
pub mod app;
pub mod ui;
pub mod workspace_io;

pub mod file_picker;
pub use razinux_platform::kwin_foreground;
pub mod macro_editor;
pub mod profile_files;
pub mod recording_control;
mod window_picker;

mod atomic_files;
pub mod capture_files;
use razinux_platform::foreground;
mod keyboard_geometry;
mod login_startup;
use razinux_platform::x11_window_picker;

pub mod capture_control;

pub mod preferences;

pub mod search;

pub mod native_backend;
mod native_buttons;
mod native_dpi;
mod native_foreground;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
mod native_keyboard;
mod native_leviathan;
mod native_lighting;
mod native_macro_test;
#[cfg(feature = "naga-onboard-profile-write-lab")]
mod native_onboard;
mod native_power;
mod native_read;
mod native_receiver_links;
pub mod workspace_connection;

pub mod recording_io;
