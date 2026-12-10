#![forbid(unsafe_code)]
pub mod app;
pub mod ui;
pub mod workspace_io;

pub mod file_picker;
pub mod macro_editor;
pub mod profile_files;
pub mod recording_control;
mod window_picker;

mod atomic_files;
pub mod capture_files;

pub mod capture_control;

pub mod preferences;

pub mod search;

pub mod native_backend;
mod native_dpi;
pub mod workspace_connection;

pub mod recording_io;
