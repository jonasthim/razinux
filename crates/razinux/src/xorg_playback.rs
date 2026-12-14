//! Read-only XI2 admission for a local Xorg session.
use std::{
    env, fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use x11rb::{
    protocol::{
        xinput::{ConnectionExt as _, DeviceType, XIGetPropertyItems},
        xproto::{Atom, AtomEnum, ConnectionExt as _},
    },
    rust_connection::RustConnection,
};

/// An isolated playback worker's only view of the X server.
pub struct XorgAdmission {
    connection: RustConnection,
    node_property: Atom,
    source: PathBuf,
    name: String,
}

impl XorgAdmission {
    /// Use XI2 when the resident was started on X11. A Wayland session may
    /// export DISPLAY for Xwayland, which cannot admit native seat devices.
    pub fn session_display() -> io::Result<Option<String>> {
        let session = env::var("XDG_SESSION_TYPE").ok();
        let wayland = env::var_os("WAYLAND_DISPLAY").is_some();
        let display = env::var("DISPLAY")
            .ok()
            .filter(|value| local_display(value));
        match session.as_deref() {
            Some("x11") => display
                .map(Some)
                .ok_or_else(|| io::Error::other("Macro playback needs a local Xorg display")),
            None if !wayland => Ok(display),
            _ => Ok(None),
        }
    }

    pub fn connect(display: &str, syspath: &Path, instance: u64) -> io::Result<Self> {
        if !local_display(display) {
            return Err(io::Error::other(
                "Macro playback needs a local Xorg display",
            ));
        }
        let (connection, _) = x11rb::connect(Some(display)).map_err(xorg_error)?;
        let version = connection
            .xinput_xi_query_version(2, 0)
            .map_err(xorg_error)?
            .reply()
            .map_err(xorg_error)?;
        if version.major_version < 2 {
            return Err(io::Error::other(
                "The Xorg display does not provide XI2 admission",
            ));
        }
        let node_property = connection
            .intern_atom(false, b"Device Node")
            .map_err(xorg_error)?
            .reply()
            .map_err(xorg_error)?
            .atom;
        Ok(Self {
            connection,
            node_property,
            source: syspath.into(),
            name: format!("Razinux macro output {instance:x}"),
        })
    }

    /// Check only enabled, attached XI2 slaves for the worker's own event node.
    /// This establishes server admission, not receipt by a client window.
    pub fn ready(&self) -> io::Result<bool> {
        let Some(node) = event_node(&self.source)? else {
            return Ok(false);
        };
        let devices = self
            .connection
            .xinput_xi_query_device(0u16)
            .map_err(xorg_error)?
            .reply()
            .map_err(xorg_error)?;
        let string = Atom::from(AtomEnum::STRING);
        for device in devices.infos {
            if !device.enabled
                || device.attachment == 0
                || !matches!(
                    device.type_,
                    DeviceType::SLAVE_KEYBOARD | DeviceType::SLAVE_POINTER
                )
                || device.name != self.name.as_bytes()
            {
                continue;
            }
            let property = self
                .connection
                .xinput_xi_get_property(device.deviceid, false, self.node_property, string, 0, 16)
                .map_err(xorg_error)?
                .reply()
                .map_err(xorg_error)?;
            if property.bytes_after == 0
                && property.type_ == string
                && let XIGetPropertyItems::Data8(actual) = property.items
                && matches_source(
                    self.name.as_bytes(),
                    &device.name,
                    node.as_os_str().as_bytes(),
                    &actual,
                )
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub(crate) fn local_display(display: &str) -> bool {
    display.starts_with(':') || display.starts_with("unix:")
}

fn event_node(syspath: &Path) -> io::Result<Option<PathBuf>> {
    let mut node = None;
    for entry in fs::read_dir(syspath)? {
        let name = entry?.file_name();
        let Some(number) = name.as_bytes().strip_prefix(b"event") else {
            continue;
        };
        if number.is_empty() || !number.iter().all(u8::is_ascii_digit) {
            continue;
        }
        if node.replace(Path::new("/dev/input").join(name)).is_some() {
            return Err(io::Error::other(
                "Virtual output exposed more than one Linux event node",
            ));
        }
    }
    Ok(node)
}

fn matches_source(expected_name: &[u8], name: &[u8], expected_node: &[u8], node: &[u8]) -> bool {
    name == expected_name && node == expected_node
}

fn xorg_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("Xorg input admission: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_matching_name_whose_event_node_belongs_to_another_source() {
        let name = b"Razinux macro output 13";
        assert!(matches_source(
            name,
            name,
            b"/dev/input/event2",
            b"/dev/input/event2"
        ));
        assert!(!matches_source(
            name,
            name,
            b"/dev/input/event2",
            b"/dev/input/event3"
        ));
        assert!(!matches_source(
            name,
            b"Razinux macro output 130",
            b"/dev/input/event2",
            b"/dev/input/event2"
        ));
    }
}
