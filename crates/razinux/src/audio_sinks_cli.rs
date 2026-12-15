use razinux_core::{
    audio_inventory::{PlaybackObservation, PlaybackSink, UsbPlaybackParent},
    inventory::{UsbGeneration, UsbParent},
};
use razinux_platform::playback_endpoints::{graph_cookie, observe_playback, read_graph};
use std::{
    ffi::{OsStr, OsString},
    io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::Path,
    process::ExitCode,
};

pub(super) fn observe() -> io::Result<PlaybackObservation> {
    let graph = read_graph()?;
    observe_graph(&graph, Path::new("/sys"))
}

pub(super) fn observe_graph(
    graph: &[serde_json::Value],
    sysfs: &Path,
) -> io::Result<PlaybackObservation> {
    let graph_cookie = graph_cookie(graph)?;
    let sinks = observe_playback(graph, sysfs)
        .into_iter()
        .map(|sink| PlaybackSink {
            serial: sink.serial,
            node_name: sink.node_name,
            stereo: sink.stereo,
            usb: sink.usb.map(|usb| UsbPlaybackParent {
                alsa_card: usb.alsa_card,
                pipewire_device_serial: usb.pipewire_device_serial,
                parent: UsbParent {
                    generation: UsbGeneration {
                        sysfs_path: usb.parent.sysfs_path.into_os_string().into_vec(),
                        device: usb.parent.device,
                        inode: usb.parent.inode,
                        changed: usb.parent.changed,
                        changed_ns: usb.parent.changed_ns,
                    },
                    vendor_id: usb.parent.vendor_id,
                    product_id: usb.parent.product_id,
                    product: usb.parent.product,
                },
            }),
        })
        .collect();
    Ok(PlaybackObservation {
        graph_cookie,
        sinks,
    })
}

pub fn command(args: &[OsString]) -> ExitCode {
    let as_json = match args {
        [] => false,
        [option] if option == "--json" => true,
        [option] if option == "--help" => {
            println!("Usage: razinux audio-sinks [--json]");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("Usage: razinux audio-sinks [--json]");
            return ExitCode::from(2);
        }
    };
    let observation = match observe() {
        Ok(observation) => observation,
        Err(error) => {
            eprintln!("Cannot observe playback sinks: {error}");
            return ExitCode::FAILURE;
        }
    };
    if as_json {
        match serde_json::to_string_pretty(&observation) {
            Ok(document) => println!("{document}"),
            Err(error) => {
                eprintln!("Cannot encode playback sinks: {error}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    println!("PipeWire graph cookie: {}", observation.graph_cookie);
    if observation.sinks.is_empty() {
        println!("No PipeWire playback sinks observed.");
    }
    for endpoint in observation.sinks {
        let layout = if endpoint.stereo {
            "stereo"
        } else {
            "other layout"
        };
        print!(
            "Serial {} {:?} ({layout})",
            endpoint.serial, endpoint.node_name
        );
        if let Some(usb) = endpoint.usb {
            print!(
                " USB {:04x}:{:04x} {:?}, ALSA card {}",
                usb.parent.vendor_id,
                usb.parent.product_id,
                OsStr::from_bytes(&usb.parent.generation.sysfs_path),
                usb.alsa_card
            );
        }
        println!();
    }
    ExitCode::SUCCESS
}
