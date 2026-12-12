//! Read-only association of PipeWire playback sinks with Linux USB parents.
//! A sink serial and its USB parent describe the current graph and USB
//! attachment. Re-observe them before routing.
use crate::hid::{UsbParentObservation, observe_usb_parent};
use serde::Serialize;
use serde_json::Value;
use std::{fs, io, os::unix::fs::MetadataExt, path::Path, process::Command};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaybackEndpoint {
    pub serial: u64,
    pub node_name: String,
    pub stereo: bool,
    pub usb: Option<UsbPlaybackAssociation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsbPlaybackAssociation {
    pub alsa_card: u32,
    pub pipewire_device_serial: u64,
    pub parent: UsbParentObservation,
}

/// Request one snapshot from the current user's PipeWire server.
pub fn read_graph() -> io::Result<Vec<Value>> {
    read_graph_from(None)
}

/// Read from an explicit remote when the caller has pinned its socket.
pub fn read_graph_from(remote: Option<&Path>) -> io::Result<Vec<Value>> {
    let mut command = Command::new("/usr/bin/timeout");
    command.args(["--signal=KILL", "5s", "/usr/bin/pw-dump"]);
    if let Some(remote) = remote {
        command.env("PIPEWIRE_REMOTE", remote);
    }
    let result = command.output()?;
    if !result.status.success() {
        return Err(io::Error::other(
            "could not inspect the current user PipeWire server",
        ));
    }
    serde_json::from_slice(&result.stdout)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Return the cookie of the one core in a snapshot. Object serials can repeat
/// after PipeWire restarts.
pub fn graph_cookie(graph: &[Value]) -> io::Result<u32> {
    let mut cores = graph
        .iter()
        .filter(|item| item["type"] == "PipeWire:Interface:Core");
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid PipeWire core identity");
    let core = cores.next().ok_or_else(invalid)?;
    if cores.next().is_some() || core["id"].as_u64() != Some(0) {
        return Err(invalid());
    }
    core["info"]["cookie"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(invalid)
}

/// Smart-filter sinks are inserted into a route and cannot be selected as its target.
pub fn is_playback_target(node: &Value) -> bool {
    let props = &node["info"]["props"];
    node["type"] == "PipeWire:Interface:Node"
        && props["media.class"] == "Audio/Sink"
        && props["filter.smart"] != true
}

/// Check the currently exposed input ports for the stereo route.
pub fn has_stereo_input_ports(graph: &[Value], node_id: u64) -> bool {
    let mut channels: Vec<_> = graph
        .iter()
        .filter(|port| {
            let info = &port["info"];
            port["type"] == "PipeWire:Interface:Port"
                && info["direction"] == "input"
                && info["props"]["node.id"].as_u64() == Some(node_id)
        })
        .map(|port| {
            port["info"]["props"]["audio.channel"]
                .as_str()
                .unwrap_or_default()
        })
        .collect();
    channels.sort_unstable();
    channels == ["FL", "FR"]
}

/// Return observed target sinks, including those without a corroborated USB parent.
/// A package can offer manual routing even when a sink has no kernel USB device.
pub fn observe_playback(graph: &[Value], sysfs_root: &Path) -> Vec<PlaybackEndpoint> {
    let nodes = || {
        graph
            .iter()
            .filter(|item| item["type"] == "PipeWire:Interface:Node")
    };
    let sysfs_root = sysfs_root.canonicalize().ok();
    let mut result = Vec::new();
    for node in nodes().filter(|item| is_playback_target(item)) {
        let props = &node["info"]["props"];
        let (Some(node_id), Some(serial), Some(name)) = (
            node["id"].as_u64(),
            props["object.serial"].as_u64().filter(|&value| value != 0),
            props["node.name"].as_str().filter(|name| !name.is_empty()),
        ) else {
            continue;
        };
        if nodes()
            .filter(|other| other["info"]["props"]["object.serial"].as_u64() == Some(serial))
            .count()
            != 1
        {
            continue;
        }
        let usb = sysfs_root
            .as_deref()
            .and_then(|root| associate_usb(graph, props, root));
        result.push(PlaybackEndpoint {
            serial,
            node_name: name.to_owned(),
            stereo: has_stereo_input_ports(graph, node_id),
            usb,
        });
    }
    result.sort_unstable_by_key(|endpoint| endpoint.serial);
    result
}

fn associate_usb(graph: &[Value], node: &Value, root: &Path) -> Option<UsbPlaybackAssociation> {
    let device_id = node["device.id"].as_u64()?;
    let card = u32::try_from(node["api.alsa.pcm.card"].as_u64()?).ok()?;
    let mut devices = graph.iter().filter(|item| {
        item["type"] == "PipeWire:Interface:Device" && item["id"].as_u64() == Some(device_id)
    });
    let props = &devices.next()?["info"]["props"];
    if devices.next().is_some()
        || props["device.api"] != "alsa"
        || props["device.bus"] != "usb"
        || props["api.alsa.card"].as_u64() != Some(u64::from(card))
        || node["node.virtual"] == true
        || graph_owner(graph, node)? != graph_owner(graph, props)?
    {
        return None;
    }
    let class_link = root.join("class/sound").join(format!("card{card}"));
    let card_path = class_link.canonicalize().ok()?;
    let actual_path = card_path.strip_prefix(root).ok()?;
    let reported_path = Path::new(props["device.sysfs.path"].as_str()?)
        .strip_prefix("/")
        .ok()?;
    if !actual_path.starts_with("devices") || actual_path != reported_path {
        return None;
    }
    let vendor = usb_id(&props["device.vendor.id"])?;
    let product = usb_id(&props["device.product.id"])?;
    let before = card_stamp(&card_path)?;
    let parent = observe_usb_parent(&card_path, vendor, product).ok()??;
    if class_link.canonicalize().ok()? != card_path || card_stamp(&card_path)? != before {
        return None;
    }
    Some(UsbPlaybackAssociation {
        alsa_card: card,
        pipewire_device_serial: props["object.serial"]
            .as_u64()
            .filter(|&value| value != 0)?,
        parent,
    })
}

fn graph_owner(graph: &[Value], properties: &Value) -> Option<(u64, u64)> {
    let client_id = properties["client.id"].as_u64()?;
    let mut clients = graph.iter().filter(|item| {
        item["type"] == "PipeWire:Interface:Client" && item["id"].as_u64() == Some(client_id)
    });
    let client = &clients.next()?["info"]["props"];
    if clients.next().is_some() {
        return None;
    }
    let pid = client["pipewire.sec.pid"]
        .as_u64()
        .filter(|&value| value != 0)?;
    let uid = client["pipewire.sec.uid"].as_u64()?;
    Some((pid, uid))
}

fn usb_id(value: &Value) -> Option<u16> {
    let digits = value.as_str()?.strip_prefix("0x")?;
    if digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(digits, 16).ok()
}

fn card_stamp(path: &Path) -> Option<(u64, u64, i64, i64)> {
    let metadata = fs::metadata(path).ok()?;
    metadata.is_dir().then(|| {
        (
            metadata.dev(),
            metadata.ino(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{
        os::unix::fs::symlink,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct KernelFixture(PathBuf);

    impl KernelFixture {
        const CARD: &str = "devices/pci0000:00/0000:02:00.0/usb3/3-2/3-2:1.0/sound/card4";
        const USB: &str = "devices/pci0000:00/0000:02:00.0/usb3/3-2";

        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "razinux-playback-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            let root = Self(path.canonicalize().unwrap());
            fs::create_dir_all(root.0.join(Self::CARD)).unwrap();
            fs::create_dir_all(root.0.join("class/sound")).unwrap();
            symlink(root.0.join(Self::CARD), root.0.join("class/sound/card4")).unwrap();
            let usb = root.0.join(Self::USB);
            fs::write(usb.join("uevent"), "DEVTYPE=usb_device\n").unwrap();
            fs::write(usb.join("idVendor"), "0b05\n").unwrap();
            fs::write(usb.join("idProduct"), "1a5c\n").unwrap();
            root
        }
    }

    impl Drop for KernelFixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn graph() -> Vec<Value> {
        vec![
            json!({"type":"PipeWire:Interface:Device","id":53,"info":{"props":{
                "api.alsa.card":4,"device.api":"alsa","device.bus":"usb",
                "device.vendor.id":"0x0b05","device.product.id":"0x1a5c",
                "device.sysfs.path":format!("/{}", KernelFixture::CARD),"object.serial":53,
                "client.id":42
            }}}),
            json!({"type":"PipeWire:Interface:Node","id":61,"info":{"props":{
                "device.id":53,"api.alsa.pcm.card":4,"object.serial":70,
                "node.name":"speaker","media.class":"Audio/Sink","client.id":33
            }}}),
            json!({"type":"PipeWire:Interface:Node","id":66,"info":{"props":{
                "device.id":53,"api.alsa.pcm.card":4,"object.serial":71,
                "node.name":"headphones","media.class":"Audio/Sink","client.id":33
            }}}),
            json!({"type":"PipeWire:Interface:Port","info":{"direction":"input","props":{
                "node.id":66,"audio.channel":"FL"
            }}}),
            json!({"type":"PipeWire:Interface:Port","info":{"direction":"input","props":{
                "node.id":66,"audio.channel":"FR"
            }}}),
            json!({"type":"PipeWire:Interface:Node","id":67,"info":{"props":{
                "device.id":53,"api.alsa.pcm.card":4,"object.serial":72,
                "node.name":"line","media.class":"Audio/Source"
            }}}),
            json!({"type":"PipeWire:Interface:Client","id":33,"info":{"props":{
                "pipewire.sec.pid":123,"pipewire.sec.uid":1000
            }}}),
            json!({"type":"PipeWire:Interface:Client","id":42,"info":{"props":{
                "pipewire.sec.pid":123,"pipewire.sec.uid":1000
            }}}),
        ]
    }

    #[test]
    fn keeps_separate_sink_serials_with_one_observed_usb_parent() {
        let kernel = KernelFixture::new();
        let endpoints = observe_playback(&graph(), &kernel.0);
        assert_eq!(endpoints.len(), 2);
        let speaker = &endpoints[0];
        let headphones = &endpoints[1];
        assert_eq!((speaker.serial, headphones.serial), (70, 71));
        let usb = headphones.usb.as_ref().unwrap();
        assert_eq!(speaker.usb.as_ref(), Some(usb));
        assert_eq!(usb.parent.sysfs_path, kernel.0.join(KernelFixture::USB));
        assert_eq!((usb.alsa_card, usb.pipewire_device_serial), (4, 53));
        assert!(headphones.stereo && !speaker.stereo);
    }

    #[test]
    fn retains_the_raw_sink_when_the_graph_and_kernel_disagree() {
        let kernel = KernelFixture::new();
        let mut graph = graph();
        graph[0]["info"]["props"]["device.product.id"] = json!("0x1a5d");
        assert!(
            observe_playback(&graph, &kernel.0)
                .iter()
                .all(|endpoint| endpoint.usb.is_none())
        );

        graph[0]["info"]["props"]["device.product.id"] = json!("0x1a5c");
        graph[1]["info"]["props"]["api.alsa.pcm.card"] = json!(5);
        let endpoints = observe_playback(&graph, &kernel.0);
        assert!(endpoints[0].usb.is_none() && endpoints[1].usb.is_some());

        let card = kernel.0.join("class/sound/card4");
        fs::remove_file(&card).unwrap();
        symlink(kernel.0.join(KernelFixture::USB), card).unwrap();
        assert!(
            observe_playback(&graph, &kernel.0)
                .iter()
                .all(|endpoint| endpoint.usb.is_none())
        );
    }

    #[test]
    fn duplicate_graph_serials_are_never_returned_as_selectable_sinks() {
        let kernel = KernelFixture::new();
        let mut graph = graph();
        graph[2]["info"]["props"]["object.serial"] = json!(70);
        assert!(observe_playback(&graph, &kernel.0).is_empty());
    }

    #[test]
    fn a_smart_filter_sink_is_not_a_playback_target() {
        let kernel = KernelFixture::new();
        let mut graph = graph();
        graph[2]["info"]["props"]["filter.smart"] = json!(true);
        assert_eq!(
            observe_playback(&graph, &kernel.0)
                .iter()
                .map(|endpoint| endpoint.serial)
                .collect::<Vec<_>>(),
            [70]
        );
    }

    #[test]
    fn a_sink_owned_by_another_client_process_has_no_usb_association() {
        let kernel = KernelFixture::new();
        let mut graph = graph();
        graph.last_mut().unwrap()["info"]["props"]["pipewire.sec.pid"] = json!(456);
        assert!(
            observe_playback(&graph, &kernel.0)
                .iter()
                .all(|endpoint| endpoint.usb.is_none())
        );
    }
}
