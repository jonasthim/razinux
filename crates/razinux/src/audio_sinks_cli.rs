use razinux_core::{
    audio_inventory::{PlaybackObservation, PlaybackSink, UsbPlaybackParent},
    inventory::{UsbGeneration, UsbParent},
};
use razinux_platform::playback_endpoints::{graph_cookie, observe_playback, read_graph};
use std::{ffi::OsString, io, os::unix::ffi::OsStringExt, path::Path, process::ExitCode};

pub(super) fn observe_for_resident() -> io::Result<PlaybackObservation> {
    let graph = read_graph()?;
    let graph_cookie = graph_cookie(&graph)?;
    let sinks = observe_playback(&graph, Path::new("/sys"))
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
    let graph = match read_graph() {
        Ok(graph) => graph,
        Err(error) => {
            eprintln!("Cannot observe playback sinks: {error}");
            return ExitCode::FAILURE;
        }
    };
    let endpoints = observe_playback(&graph, Path::new("/sys"));
    if as_json {
        match serde_json::to_string_pretty(&endpoints) {
            Ok(document) => println!("{document}"),
            Err(error) => {
                eprintln!("Cannot encode playback sinks: {error}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    if endpoints.is_empty() {
        println!("No PipeWire playback sinks observed.");
    }
    for endpoint in endpoints {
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
                usb.parent.vendor_id, usb.parent.product_id, usb.parent.sysfs_path, usb.alsa_card
            );
        }
        println!();
    }
    ExitCode::SUCCESS
}
