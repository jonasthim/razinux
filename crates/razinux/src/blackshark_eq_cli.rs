use crate::resident_equalizer::{Announcement, LeviathanPreparation, Preparation};
use razinux_audio::{
    BLACKSHARK_REFERENCE_SOURCE_LIMIT, BlackSharkEqConfig, GAINS, LEVIATHAN_REFERENCE_SOURCE_LIMIT,
    LeviathanEqConfig, LeviathanStereoProcessor, ReferenceImportError, SAMPLE_RATE,
    import_blackshark_reference, import_leviathan_reference,
};
use razinux_core::{
    ProfileId,
    inventory::UsbParent,
    ipc::{EqualizerRouteRequest, LeviathanStereoRouteRequest, PlaybackEqualizerSettings},
};
use razinux_platform::playback_endpoints::{
    graph_cookie, has_stereo_input_ports, is_playback_target, read_graph_from,
};
use razinux_service::session::Client;
use rustix::{
    fs::{self, FlockOperation, MemfdFlags, Mode, OFlags, SealFlags},
    io::{FdFlags, fcntl_setfd},
    process::{Signal, geteuid, getppid, set_parent_process_death_signal},
};
use serde_json::Value;
use std::{
    env,
    ffi::{CString, OsStr, OsString},
    fs::{File, OpenOptions},
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read, Seek, Write},
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStrExt,
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
            process::CommandExt,
        },
    },
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

const USAGE: &str = "Usage: razinux blackshark-eq --target-serial ID --target-cookie COOKIE --reference PATH --gains PATH --consent\n       razinux blackshark-eq import-reference SOURCE DESTINATION";
const LEVIATHAN_USAGE: &str = "Usage: razinux leviathan-stereo --target-serial ID --target-cookie COOKIE --dialogue-level off|0..100 [--reference PATH --gains PATH] [--device USB_SYSFS_PATH] --consent\n       razinux leviathan-stereo import-reference SOURCE DESTINATION";
const RESIDENT_USAGE: &str = "Usage:\n  razinux blackshark-eq resident status\n  razinux blackshark-eq resident stop JOB\n  razinux blackshark-eq resident start --target-serial ID --target-cookie COOKIE --reference PATH --gains PATH --consent\n  razinux blackshark-eq resident start-usb USB_SYSFS_PATH --target-serial ID --target-cookie COOKIE --reference PATH --gains PATH --consent";
const GRAPH: &str = include_str!("blackshark_eq_route.conf");
const CONTEXT: &str = r#"
context.properties = { core.daemon = false }
context.spa-libs = {
    audio.convert.* = audioconvert/libspa-audioconvert
    support.* = support/libspa-support
}
context.modules = [
    { name = libpipewire-module-protocol-native }
    { name = libpipewire-module-client-node }
    { name = libpipewire-module-adapter }
]
"#;
const PLUGIN: &str = "librazinux_audio.so";
const GAINS_FILE_LIMIT: u64 = 4096;
const PREPARATION_LIMIT: u64 = 32 * 1024;

struct Options<'a> {
    serial: u64,
    cookie: u32,
    reference: &'a Path,
    gains: &'a Path,
}

struct LeviathanOptions<'a> {
    serial: u64,
    cookie: u32,
    level: Option<u8>,
    equalizer: Option<(&'a Path, &'a Path)>,
    device: Option<&'a Path>,
}

fn parse_leviathan(args: &[OsString]) -> Option<LeviathanOptions<'_>> {
    let mut args = args.iter();
    let (mut serial, mut cookie, mut level, mut device, mut consent) =
        (None, None, None, None, false);
    let (mut reference, mut gains) = (None, None);
    while let Some(flag) = args.next() {
        match flag.to_str()? {
            "--target-serial" if serial.is_none() => {
                serial = Some(args.next()?.to_str()?.parse().ok()?)
            }
            "--target-cookie" if cookie.is_none() => {
                cookie = Some(args.next()?.to_str()?.parse().ok()?)
            }
            "--dialogue-level" if level.is_none() => {
                let value = args.next()?.to_str()?;
                level = Some(if value == "off" {
                    None
                } else {
                    let value = value.parse::<u8>().ok()?;
                    if value > 100 {
                        return None;
                    }
                    Some(value)
                });
            }
            "--reference" if reference.is_none() => reference = Some(Path::new(args.next()?)),
            "--gains" if gains.is_none() => gains = Some(Path::new(args.next()?)),
            "--device" if device.is_none() => {
                let path = Path::new(args.next()?);
                if !path.is_absolute() {
                    return None;
                }
                device = Some(path);
            }
            "--consent" if !consent => consent = true,
            _ => return None,
        }
    }
    let equalizer = match (reference, gains) {
        (None, None) => None,
        (Some(reference), Some(gains)) => Some((reference, gains)),
        _ => return None,
    };
    let serial = serial?;
    (consent && serial != 0).then_some(LeviathanOptions {
        serial,
        cookie: cookie?,
        level: level?,
        equalizer,
        device,
    })
}

pub fn leviathan_command(args: &[OsString]) -> ExitCode {
    if let [mode, rest @ ..] = args
        && mode == "import-reference"
    {
        return import_reference_command(
            rest,
            "leviathan-stereo",
            "Leviathan speaker",
            LEVIATHAN_REFERENCE_SOURCE_LIMIT,
            import_leviathan_reference,
        );
    }
    if let [mode, rest @ ..] = args
        && mode == "resident"
    {
        return leviathan_resident_command(rest);
    }
    if args == [OsStr::new("--help")] {
        println!("{LEVIATHAN_USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(options) = parse_leviathan(args) else {
        eprintln!("{LEVIATHAN_USAGE}");
        return ExitCode::from(2);
    };
    let result = (|| {
        let equalizer = leviathan_equalizer_settings(options.equalizer)?;
        let processor = prepare_leviathan_processor(options.level, equalizer.as_ref())?;
        run_route(
            options.serial,
            options.cookie,
            processor,
            false,
            None,
            options.device,
        )
    })();
    let Err(error) = result;
    eprintln!("Leviathan stereo playback: {error}");
    ExitCode::FAILURE
}

fn import_reference_command(
    args: &[OsString],
    command: &str,
    name: &str,
    limit: usize,
    import: fn(&[u8]) -> Result<Vec<u8>, ReferenceImportError>,
) -> ExitCode {
    let [source, destination] = args else {
        eprintln!("Usage: razinux {command} import-reference SOURCE DESTINATION");
        return ExitCode::from(2);
    };
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let source = local_content(Path::new(source), limit as u64)?;
        let reference = import(&source)?;
        write_reference(Path::new(destination), &reference)?;
        println!(
            "Verified {name} configuration imported to {:?}",
            destination
        );
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{name} reference import: {error}");
            ExitCode::FAILURE
        }
    }
}

fn write_reference(destination: &Path, reference: &[u8]) -> io::Result<()> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temp = parent.join(format!(".razinux-reference-{}", ProfileId::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let result = (|| {
        file.write_all(reference)?;
        file.sync_all()?;
        match std::fs::hard_link(&temp, destination) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if local_content(destination, reference.len() as u64)
                    .as_deref()
                    .is_ok_and(|bytes| bytes == reference)
                {
                    Ok(())
                } else {
                    Err(io::Error::other(
                        "Destination already contains a different file",
                    ))
                }
            }
            Err(error) => Err(error),
        }
    })();
    let _ = std::fs::remove_file(temp);
    result
}

const LEVIATHAN_RESIDENT_USAGE: &str = "Usage: razinux leviathan-stereo resident start --target-serial ID --target-cookie COOKIE --dialogue-level off|0..100 [--reference PATH --gains PATH] [--device USB_SYSFS_PATH] --consent\n       razinux leviathan-stereo resident status\n       razinux leviathan-stereo resident stop JOB";

fn leviathan_resident_command(args: &[OsString]) -> ExitCode {
    if args == [OsStr::new("--help")] {
        println!("{LEVIATHAN_RESIDENT_USAGE}");
        return ExitCode::SUCCESS;
    }
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let runtime = runtime_directory()?;
        let mut client = Client::connect(&runtime)?;
        match args {
            [mode, flags @ ..] if mode == "start" => {
                let options = parse_leviathan(flags).ok_or(LEVIATHAN_RESIDENT_USAGE)?;
                let request = LeviathanStereoRouteRequest {
                    graph_cookie: options.cookie,
                    target_serial: options.serial,
                    dialogue_level: options.level,
                    equalizer: leviathan_equalizer_settings(options.equalizer)?,
                };
                let state = if let Some(path) = options.device {
                    let observed = client.observe_audio_playback()?;
                    let usb = observed.sinks.iter().find(|sink| sink.serial == options.serial)
                        .and_then(|sink| sink.usb.as_ref())
                        .filter(|usb| usb.parent.generation.sysfs_path == path.as_os_str().as_bytes())
                        .filter(|usb| observed.contains_usb_leviathan_target(&usb.parent, options.cookie, options.serial))
                        .ok_or("Select a current stereo sink belonging to the specified Leviathan V2 USB connection")?;
                    client.start_usb_leviathan_stereo(usb.parent.clone(), request, true)?
                } else {
                    client.start_leviathan_stereo(request, true)?
                };
                println!("{}", serde_json::to_string_pretty(&state)?);
            }
            [mode] if mode == "status" => println!(
                "{}",
                serde_json::to_string_pretty(&client.observe_equalizer()?)?
            ),
            [mode, id] if mode == "stop" => {
                let id = id
                    .to_str()
                    .and_then(|value| ProfileId::parse_str(value).ok())
                    .ok_or(LEVIATHAN_RESIDENT_USAGE)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&client.stop_equalizer(id)?)?
                );
            }
            _ => return Err(LEVIATHAN_RESIDENT_USAGE.into()),
        }
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Leviathan stereo playback: {error}");
            ExitCode::FAILURE
        }
    }
}

pub fn command(args: &[OsString]) -> ExitCode {
    if let [mode, rest @ ..] = args
        && mode == "import-reference"
    {
        return import_reference_command(
            rest,
            "blackshark-eq",
            "BlackShark headphone",
            BLACKSHARK_REFERENCE_SOURCE_LIMIT,
            import_blackshark_reference,
        );
    }
    if let [mode, rest @ ..] = args
        && mode == "resident"
    {
        return resident_command(rest);
    }
    if args == [OsStr::new("--help")] {
        println!("{USAGE}\n{RESIDENT_USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(options) = parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let Err(error) = run(options, None);
    eprintln!("BlackShark playback EQ: {error}");
    ExitCode::FAILURE
}

fn resident_command(args: &[OsString]) -> ExitCode {
    if args == [OsStr::new("--help")] {
        println!("{RESIDENT_USAGE}");
        return ExitCode::SUCCESS;
    }
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let runtime = runtime_directory()?;
        match args {
            [mode, flags @ ..] if mode == "start" => start_resident(&runtime, flags, None)?,
            [mode, device, flags @ ..] if mode == "start-usb" => {
                start_resident(&runtime, flags, Some(Path::new(device)))?;
            }
            [mode] if mode == "status" => {
                let state = Client::connect(&runtime)?.observe_equalizer()?;
                println!("{}", serde_json::to_string_pretty(&state)?);
            }
            [mode, id] if mode == "stop" => {
                let id = id
                    .to_str()
                    .and_then(|value| ProfileId::parse_str(value).ok())
                    .ok_or(RESIDENT_USAGE)?;
                let state = Client::connect(&runtime)?.stop_equalizer(id)?;
                println!("{}", serde_json::to_string_pretty(&state)?);
            }
            _ => return Err(RESIDENT_USAGE.into()),
        }
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("BlackShark playback EQ: {error}");
            ExitCode::FAILURE
        }
    }
}

fn start_resident(
    runtime: &Path,
    flags: &[OsString],
    usb_path: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let options = parse(flags).ok_or(RESIDENT_USAGE)?;
    if usb_path.is_some_and(|path| !path.is_absolute()) {
        return Err("Select the absolute USB sysfs path from the playback observation".into());
    }
    let request = EqualizerRouteRequest {
        target_serial: options.serial,
        graph_cookie: options.cookie,
        reference: env::current_dir()?
            .join(options.reference)
            .as_os_str()
            .as_bytes()
            .to_vec(),
        gains: serde_json::from_slice(&local_content(options.gains, GAINS_FILE_LIMIT)?)?,
    };
    let mut client = Client::connect(runtime)?;
    let status = if let Some(path) = usb_path {
        let observed = client.observe_audio_playback()?;
        let usb = observed
            .sinks
            .iter()
            .find(|sink| sink.serial == request.target_serial)
            .and_then(|sink| sink.usb.as_ref())
            .filter(|usb| usb.parent.generation.sysfs_path == path.as_os_str().as_bytes())
            .filter(|usb| {
                observed.contains_usb_equalizer_target(
                    &usb.parent,
                    request.graph_cookie,
                    request.target_serial,
                )
            })
            .ok_or(
                "Select a current stereo sink and USB parent from razinux service audio-sinks",
            )?;
        client.start_usb_equalizer(usb.parent.clone(), request, true)?
    } else {
        client.start_equalizer(request, true)?
    };
    println!("{}", serde_json::to_string_pretty(&status)?);
    Ok(())
}

pub fn prepare_resident(parent: &OsStr, args: &[OsString]) -> ExitCode {
    let result = (|| -> Result<std::convert::Infallible, Box<dyn std::error::Error>> {
        let expected = parent
            .to_str()
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or("invalid equaliser worker parent")?;
        razinux_platform::worker_parent::guard(expected)?;
        let options = parse(args).ok_or(RESIDENT_USAGE)?;
        let preparation = serde_json::from_slice::<Preparation>(&local_content(
            options.gains,
            PREPARATION_LIMIT,
        )?)?;
        run(options, Some(preparation))
    })();
    let Err(failure) = result;
    let _ = Announcement::rejected(failure).write();
    ExitCode::FAILURE
}

pub fn prepare_leviathan_resident(parent: &OsStr, args: &[OsString]) -> ExitCode {
    let result = (|| -> Result<std::convert::Infallible, Box<dyn std::error::Error>> {
        let expected = parent
            .to_str()
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or("invalid audio worker parent")?;
        razinux_platform::worker_parent::guard(expected)?;
        let options = parse_leviathan(args).ok_or(LEVIATHAN_RESIDENT_USAGE)?;
        let preparation = serde_json::from_slice::<LeviathanPreparation>(&local_content(
            Path::new("/proc/self/fd/0"),
            PREPARATION_LIMIT,
        )?)?;
        if preparation.dialogue_level != options.level
            || options.device.is_some()
            || options.equalizer.is_some()
        {
            return Err("The sealed playback preparation does not match the request".into());
        }
        let processor = prepare_leviathan_processor(options.level, preparation.equalizer.as_ref())?;
        run_route(
            options.serial,
            options.cookie,
            processor,
            true,
            preparation.usb.as_ref(),
            None,
        )
    })();
    let Err(failure) = result;
    let _ = Announcement::rejected(failure).write();
    ExitCode::FAILURE
}

pub fn worker(cookie: &OsStr, arguments: &OsStr, resident: bool) -> ExitCode {
    let mut loaded = false;
    let result = (|| {
        runtime_directory()?;
        let expected = cookie
            .to_str()
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or_else(|| io::Error::other("invalid PipeWire graph cookie"))?;
        let arguments = CString::new(local_content(Path::new(arguments), 16 * 1024)?)?;
        crate::pipewire_eq::run(expected, &arguments, || {
            if resident {
                Announcement::FilterLoaded.write()?;
            }
            loaded = true;
            Ok(())
        })
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if resident && !loaded {
                let _ = Announcement::rejected(error).write();
            } else {
                eprintln!("Razinux playback route: {error}");
            }
            ExitCode::FAILURE
        }
    }
}

fn parse(args: &[OsString]) -> Option<Options<'_>> {
    let mut args = args.iter();
    let (mut serial, mut cookie, mut reference, mut gains, mut consent) =
        (None, None, None, None, false);
    while let Some(flag) = args.next() {
        match flag.to_str()? {
            "--target-serial" if serial.is_none() => {
                serial = Some(args.next()?.to_str()?.parse().ok()?)
            }
            "--target-cookie" if cookie.is_none() => {
                cookie = Some(args.next()?.to_str()?.parse().ok()?)
            }
            "--reference" if reference.is_none() => reference = Some(Path::new(args.next()?)),
            "--gains" if gains.is_none() => gains = Some(Path::new(args.next()?)),
            "--consent" if !consent => consent = true,
            _ => return None,
        }
    }
    let serial = serial?;
    (consent && serial != 0).then_some(Options {
        serial,
        cookie: cookie?,
        reference: reference?,
        gains: gains?,
    })
}

fn local_content(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    // Open non-blocking so an accidentally supplied FIFO cannot stall admission.
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(OFlags::NONBLOCK.bits() as i32)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular EQ input file"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("EQ input file exceeds its size limit"));
    }
    Ok(bytes)
}

pub(crate) fn snapshot(name: &str, data: &[u8], flags: MemfdFlags) -> io::Result<File> {
    // Keep anonymous, sealed copies through exec so the two channels always
    // use exactly the files that passed admission.
    let mut file = File::from(fs::memfd_create(name, flags | MemfdFlags::ALLOW_SEALING)?);
    file.write_all(data)?;
    file.rewind()?;
    fs::fcntl_add_seals(
        &file,
        SealFlags::WRITE | SealFlags::GROW | SealFlags::SHRINK | SealFlags::SEAL,
    )?;
    Ok(file)
}

fn descriptor_path(file: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

fn route_target(graph: &[Value], serial: u64, group: &str) -> io::Result<String> {
    let policy_available = graph.iter().any(|item| {
        let props = &item["info"]["props"];
        item["type"] == "PipeWire:Interface:Client"
            && props["application.process.binary"] == "wireplumber"
            && props["application.version"]
                .as_str()
                .is_some_and(supported_policy)
    });
    if !policy_available {
        return Err(io::Error::other(
            "WirePlumber 0.5.18 or later is required for this EQ route",
        ));
    }
    let nodes = || {
        graph
            .iter()
            .filter(|item| item["type"] == "PipeWire:Interface:Node")
    };
    let blackshark_group = format!("razinux.blackshark.eq.{serial}");
    let leviathan_group = format!("razinux.leviathan.stereo.{serial}");
    if nodes().any(|item| {
        let existing = item["info"]["props"]["node.link-group"].as_str();
        [group, &blackshark_group, &leviathan_group]
            .into_iter()
            .any(|name| existing == Some(name))
    }) {
        return Err(io::Error::other(
            "a Razinux playback route already exists for this sink",
        ));
    }
    let mut matches =
        nodes().filter(|item| item["info"]["props"]["object.serial"].as_u64() == Some(serial));
    let node = matches
        .next()
        .ok_or_else(|| io::Error::other("the selected sink is absent"))?;
    let props = &node["info"]["props"];
    let name = props["node.name"].as_str().filter(|name| !name.is_empty());
    let id = node["id"]
        .as_u64()
        .ok_or_else(|| io::Error::other("the selected sink has no node ID"))?;
    if matches.next().is_some() || !is_playback_target(node) {
        return Err(io::Error::other(
            "the selected serial does not identify a single playback sink",
        ));
    }
    if !has_stereo_input_ports(graph, id) {
        return Err(io::Error::other(
            "the selected sink does not expose stereo playback ports",
        ));
    }
    name.map(str::to_owned)
        .ok_or_else(|| io::Error::other("the selected sink has no name"))
}

fn check_usb_scope(
    graph: &[Value],
    sysfs: &Path,
    device: &UsbParent,
    graph_cookie: u32,
    serial: u64,
) -> io::Result<()> {
    if crate::audio_sinks_cli::observe_graph(graph, sysfs)?.contains_usb_equalizer_target(
        device,
        graph_cookie,
        serial,
    ) {
        Ok(())
    } else {
        Err(io::Error::other(
            "The selected stereo sink or USB connection changed before the equaliser loaded",
        ))
    }
}

fn supported_policy(version: &str) -> bool {
    let parts: Vec<_> = version.split('.').map(str::parse::<u32>).collect();
    matches!(parts.as_slice(), [Ok(major), Ok(minor), Ok(patch), ..] if (*major, *minor, *patch) >= (0, 5, 18))
}

fn runtime_directory() -> io::Result<PathBuf> {
    let effective = geteuid();
    if effective.is_root() {
        return Err(io::Error::other(
            "start the EQ from an ordinary user audio session",
        ));
    }
    let path = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::other("XDG_RUNTIME_DIR is required for the user audio session")
        })?;
    let meta = path.metadata()?;
    if !path.is_absolute()
        || !meta.is_dir()
        || meta.uid() != effective.as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(io::Error::other(
            "the user audio runtime directory is not private",
        ));
    }
    Ok(path)
}

fn plugin_path() -> io::Result<PathBuf> {
    let executable = env::current_exe()?;
    let directory = executable
        .parent()
        .ok_or_else(|| io::Error::other("cannot resolve the executable directory"))?;
    [
        directory.join(PLUGIN),
        directory.join("../lib/razinux").join(PLUGIN),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
    .ok_or_else(|| io::Error::other(format!("{PLUGIN} is missing alongside this build")))
}

fn route_configuration(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.mode() & 0o077 != 0
        || meta.uid() != geteuid().as_raw()
    {
        return Err(io::Error::other("the EQ route file is not private"));
    }
    fs::flock(&file, FlockOperation::NonBlockingLockExclusive).map_err(|error| {
        io::Error::other(format!("could not reserve the selected sink: {error}"))
    })?;
    Ok(file)
}

fn bind_to_appimage_extraction_launcher() -> io::Result<()> {
    let (Some(directory), Some(image)) = (env::var_os("APPDIR"), env::var_os("APPIMAGE")) else {
        return Ok(());
    };
    // The pinned AppImage runtime waits for AppRun only in extract-and-run mode.
    // The mounted entry point and standalone AppRun do not use this directory.
    if !Path::new(&directory)
        .file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"appimage_extracted_"))
    {
        return Ok(());
    }

    let missing_launcher =
        || io::Error::other("the AppImage extraction launcher is no longer active");
    let parent = getppid().ok_or_else(missing_launcher)?;
    let launcher = std::fs::metadata(format!("/proc/{}/exe", parent.as_raw_nonzero()))
        .map_err(|_| missing_launcher())?;
    let image = std::fs::metadata(image)?;
    if (launcher.dev(), launcher.ino()) != (image.dev(), image.ino()) {
        return Err(missing_launcher());
    }
    // Linux retains this across the exec into the unprivileged PipeWire process.
    set_parent_process_death_signal(Some(Signal::TERM))?;
    if getppid() != Some(parent) {
        return Err(missing_launcher());
    }
    Ok(())
}

fn pinned_socket(runtime: &Path) -> io::Result<File> {
    let remote = env::var_os("PIPEWIRE_REMOTE")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OsString::from("pipewire-0"));
    let directory = env::var_os("PIPEWIRE_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| runtime.to_owned());
    let socket = File::from(fs::open(
        directory.join(remote),
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    if !socket.metadata()?.file_type().is_socket() {
        return Err(io::Error::other(
            "the selected PipeWire remote is not a Unix socket",
        ));
    }
    // Both child commands use this inode via /proc/self/fd, even if the
    // socket name is unlinked and replaced between their connections.
    fcntl_setfd(&socket, FdFlags::empty())?;
    Ok(socket)
}

struct PreparedEqualizerFiles {
    reference: Vec<u8>,
    gains: Vec<u8>,
}

enum RouteProcessor {
    BlackShark {
        reference: Vec<u8>,
        gains: Vec<u8>,
    },
    Leviathan {
        level: Option<u8>,
        equalizer: Option<PreparedEqualizerFiles>,
    },
}

fn leviathan_equalizer_settings(
    files: Option<(&Path, &Path)>,
) -> Result<Option<PlaybackEqualizerSettings>, Box<dyn std::error::Error>> {
    let Some((reference, gains)) = files else {
        return Ok(None);
    };
    let settings = PlaybackEqualizerSettings {
        reference: env::current_dir()?
            .join(reference)
            .as_os_str()
            .as_bytes()
            .to_vec(),
        gains: serde_json::from_slice(&local_content(gains, GAINS_FILE_LIMIT)?)?,
    };
    if !settings.is_valid() {
        return Err("Invalid Leviathan reference path".into());
    }
    Ok(Some(settings))
}

fn prepare_leviathan_processor(
    level: Option<u8>,
    settings: Option<&PlaybackEqualizerSettings>,
) -> Result<RouteProcessor, Box<dyn std::error::Error>> {
    let processor = LeviathanStereoProcessor::new(level)?;
    let equalizer = settings
        .map(|settings| -> Result<_, Box<dyn std::error::Error>> {
            if !settings.is_valid() {
                return Err("Invalid Leviathan reference path".into());
            }
            let reference = local_content(
                Path::new(OsStr::from_bytes(&settings.reference)),
                1024 * 1024,
            )?;
            let table = LeviathanEqConfig::from_reference_json(&reference)?;
            processor.with_equalizer(&table, settings.gains.into())?;
            Ok(PreparedEqualizerFiles {
                reference,
                gains: serde_json::to_vec(&settings.gains)?,
            })
        })
        .transpose()?;
    Ok(RouteProcessor::Leviathan { level, equalizer })
}

fn run(
    options: Options<'_>,
    preparation: Option<Preparation>,
) -> Result<std::convert::Infallible, Box<dyn std::error::Error>> {
    let reference = local_content(options.reference, 1024 * 1024)?;
    let gains = match &preparation {
        Some(preparation) => serde_json::to_vec(&preparation.gains)?,
        None => local_content(options.gains, GAINS_FILE_LIMIT)?,
    };
    let table = BlackSharkEqConfig::from_reference_json(&reference)?;
    let curve: [f32; GAINS] = serde_json::from_slice(&gains)?;
    table.prepare(curve, SAMPLE_RATE)?;

    run_route(
        options.serial,
        options.cookie,
        RouteProcessor::BlackShark { reference, gains },
        preparation.is_some(),
        preparation
            .as_ref()
            .and_then(|request| request.usb.as_ref()),
        None,
    )
}

fn run_route(
    target_serial: u64,
    cookie: u32,
    processor: RouteProcessor,
    resident: bool,
    usb_scope: Option<&UsbParent>,
    leviathan_device: Option<&Path>,
) -> Result<std::convert::Infallible, Box<dyn std::error::Error>> {
    let runtime = runtime_directory()?;
    if !resident {
        bind_to_appimage_extraction_launcher()?;
    }
    let plugin = plugin_path()?.canonicalize()?;
    let plugin = plugin
        .to_str()
        .ok_or_else(|| io::Error::other("the audio plug-in path is not UTF-8"))?;
    let (description, label, prefix) = match &processor {
        RouteProcessor::BlackShark { .. } => (
            "Razinux BlackShark playback EQ",
            "razinux_blackshark_eq",
            "razinux.blackshark.eq",
        ),
        RouteProcessor::Leviathan {
            equalizer: Some(_), ..
        } => (
            "Razinux Leviathan stereo EQ and centre focus",
            "razinux_leviathan_stereo_eq",
            "razinux.leviathan.stereo",
        ),
        RouteProcessor::Leviathan {
            equalizer: None, ..
        } => (
            "Razinux Leviathan stereo centre focus",
            "razinux_leviathan_stereo",
            "razinux.leviathan.stereo",
        ),
    };
    let socket = pinned_socket(&runtime)?;
    let remote = descriptor_path(&socket);
    let graph = read_graph_from(Some(&remote))?;
    if graph_cookie(&graph)? != cookie {
        return Err(io::Error::other(
            "the PipeWire graph changed; select a current sink with razinux audio-sinks",
        )
        .into());
    }
    if let Some(device) = usb_scope {
        match &processor {
            RouteProcessor::BlackShark { .. } => {
                check_usb_scope(&graph, Path::new("/sys"), device, cookie, target_serial)?
            }
            RouteProcessor::Leviathan { .. } => {
                let observed = crate::audio_sinks_cli::observe_graph(&graph, Path::new("/sys"))?;
                if !observed.contains_usb_leviathan_target(device, cookie, target_serial) {
                    return Err(io::Error::other("The selected stereo sink or USB connection changed before the Leviathan route loaded").into());
                }
            }
        }
    }
    if let Some(path) = leviathan_device {
        let observation = crate::audio_sinks_cli::observe_graph(&graph, Path::new("/sys"))?;
        let matched = observation.sinks.iter().any(|sink| {
            sink.serial == target_serial
                && sink.stereo
                && sink.usb.as_ref().is_some_and(|usb| {
                    usb.parent.vendor_id == 0x1532
                        && matches!(usb.parent.product_id, 0x0532 | 0x05a3)
                        && usb.parent.generation.sysfs_path == path.as_os_str().as_bytes()
                })
        });
        if observation.graph_cookie != cookie || !matched {
            return Err(io::Error::other("Select a current stereo sink belonging to the specified Leviathan V2 USB connection").into());
        }
    }
    let metadata = socket.metadata()?;
    let mut hash = DefaultHasher::new();
    (metadata.dev(), metadata.ino()).hash(&mut hash);
    // Both playback processors reserve the same selected sink for their lifetime.
    let name = format!(
        "razinux-blackshark-eq-{:016x}-{}.conf",
        hash.finish(),
        target_serial
    );
    let group = format!("{prefix}.{target_serial}");
    let target = route_target(&graph, target_serial, &group)?;
    let mut file = route_configuration(&runtime.join(&name))?;
    let matcher = serde_json::json!({ "object.serial": target_serial, "node.name": target });
    let matcher = serde_json::to_string(&matcher.to_string())?;
    let serial = target_serial.to_string();
    let plugin = serde_json::to_string(plugin)?;
    let config: String = GRAPH
        .split('@')
        .enumerate()
        .map(|(index, part)| {
            if index % 2 == 0 {
                return part;
            }
            match part {
                "SERIAL" => &serial,
                "GROUP" => &group,
                "TARGET" => &matcher,
                "PLUGIN" => &plugin,
                "DESCRIPTION" => description,
                "LABEL" => label,
                _ => unreachable!("unexpected token in the embedded PipeWire configuration"),
            }
        })
        .collect();
    let arguments = snapshot("razinux-eq-filter", config.as_bytes(), MemfdFlags::empty())?;
    file.set_len(0)?;
    file.write_all(CONTEXT.as_bytes())?;
    fcntl_setfd(&file, FdFlags::empty())?;
    let worker_mode = if resident {
        "--internal-resident-eq-route"
    } else {
        eprintln!(
            "Starting {description} for {target:?} (serial {target_serial}). Stop this process to remove it."
        );
        "--internal-eq-route"
    };
    let mut command = Command::new(crate::worker_executable()?);
    if resident {
        command.stdin(Stdio::null());
    }
    command
        .args([worker_mode, &cookie.to_string()])
        .arg(descriptor_path(&arguments))
        .env("PIPEWIRE_REMOTE", remote)
        .env("PIPEWIRE_CONFIG_DIR", runtime)
        .env_remove("PIPEWIRE_CONFIG_PREFIX")
        .env("PIPEWIRE_CONFIG_NAME", name)
        .env_remove("PIPEWIRE_NO_CONFIG");
    let _snapshots = match processor {
        RouteProcessor::BlackShark { reference, gains } => {
            let reference = snapshot("razinux-eq-reference", &reference, MemfdFlags::empty())?;
            let gains = snapshot("razinux-eq-gains", &gains, MemfdFlags::empty())?;
            command
                .env("RAZINUX_EQ_REFERENCE_FILE", descriptor_path(&reference))
                .env("RAZINUX_EQ_GAINS_FILE", descriptor_path(&gains));
            Some((reference, gains))
        }
        RouteProcessor::Leviathan { level, equalizer } => {
            let setting = level.map_or_else(|| "off".to_owned(), |value| value.to_string());
            command.env("RAZINUX_LEVIATHAN_DIALOGUE_LEVEL", setting);
            if let Some(equalizer) = equalizer {
                let reference = snapshot(
                    "razinux-leviathan-reference",
                    &equalizer.reference,
                    MemfdFlags::empty(),
                )?;
                let gains = snapshot(
                    "razinux-leviathan-gains",
                    &equalizer.gains,
                    MemfdFlags::empty(),
                )?;
                command
                    .env(
                        "RAZINUX_LEVIATHAN_REFERENCE_FILE",
                        descriptor_path(&reference),
                    )
                    .env("RAZINUX_LEVIATHAN_GAINS_FILE", descriptor_path(&gains));
                Some((reference, gains))
            } else {
                None
            }
        }
    };
    Err(command.exec().into())
}

#[cfg(test)]
mod tests {
    use std::{fs, os::unix::fs::symlink, path::PathBuf};

    use serde_json::json;

    use super::{ProfileId, check_usb_scope, parse, route_target};

    fn observed_shape() -> Vec<serde_json::Value> {
        vec![
            json!({"type": "PipeWire:Interface:Client", "info": {"props": {
                "application.process.binary": "wireplumber", "application.version": "0.5.21"
            }}}),
            json!({"type": "PipeWire:Interface:Node", "id": 20, "info": {"props": {
                "object.serial": 72, "node.name": "playback-a", "media.class": "Audio/Sink"
            }}}),
            json!({"type": "PipeWire:Interface:Node", "id": 15, "info": {"props": {
                "object.serial": 61, "node.name": "playback-b", "media.class": "Audio/Sink"
            }}}),
            json!({"type": "PipeWire:Interface:Port", "info": {"direction": "input", "props": {
                "node.id": 20, "audio.channel": "FL"
            }}}),
            json!({"type": "PipeWire:Interface:Port", "info": {"direction": "input", "props": {
                "node.id": 20, "audio.channel": "FR"
            }}}),
        ]
    }

    #[test]
    fn route_target_distinguishes_serial_from_node_id_and_requires_paired_ports() {
        let graph = observed_shape();
        assert_eq!(route_target(&graph, 72, "eq").unwrap(), "playback-a");
        assert!(route_target(&graph, 20, "eq").is_err());
        assert!(route_target(&graph, 61, "eq").is_err());
        let mut graph = graph;
        graph.push(
            json!({"type": "PipeWire:Interface:Port", "info": {"direction": "input", "props": {
                "node.id": 20, "audio.channel": "FC"
            }}}),
        );
        assert!(route_target(&graph, 72, "eq").is_err());
    }

    #[test]
    fn route_target_rejects_an_existing_route_and_old_policy() {
        let mut graph = observed_shape();
        graph.push(
            json!({"type": "PipeWire:Interface:Node", "info": {"props": {
                "node.link-group": "eq"
            }}}),
        );
        assert!(route_target(&graph, 72, "eq").is_err());
        graph.pop();
        graph[0]["info"]["props"]["application.version"] = json!("0.5.17");
        assert!(route_target(&graph, 72, "eq").is_err());
    }

    #[test]
    fn usb_scope_rejects_a_replaced_parent_even_if_the_graph_sink_is_unchanged() {
        struct Directory(PathBuf);
        impl Drop for Directory {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let sysfs =
            Directory(std::env::temp_dir().join(format!("rz-eq-usb-{}", ProfileId::new_v4())));
        let usb = sysfs.0.join("devices/pci0000:00/0000:02:00.0/usb3/3-2");
        let card = usb.join("3-2:1.0/sound/card4");
        let make_usb = || {
            fs::create_dir_all(&card).unwrap();
            fs::write(usb.join("uevent"), "DEVTYPE=usb_device\n").unwrap();
            fs::write(usb.join("idVendor"), "1532\n").unwrap();
            fs::write(usb.join("idProduct"), "0555\n").unwrap();
        };
        make_usb();
        let class = sysfs.0.join("class/sound");
        fs::create_dir_all(&class).unwrap();
        symlink(&card, class.join("card4")).unwrap();

        let mut graph = observed_shape();
        graph[1]["info"]["props"]["device.id"] = json!(53);
        graph[1]["info"]["props"]["api.alsa.pcm.card"] = json!(4);
        graph[1]["info"]["props"]["client.id"] = json!(71);
        graph.extend([
            json!({"type":"PipeWire:Interface:Core","id":0,"info":{"cookie":8}}),
            json!({"type":"PipeWire:Interface:Device","id":53,"info":{"props":{
                "api.alsa.card":4,"device.api":"alsa","device.bus":"usb",
                "device.vendor.id":"0x1532","device.product.id":"0x0555",
                "device.sysfs.path":format!("/{}", card.strip_prefix(&sysfs.0).unwrap().display()),
                "object.serial":41,"client.id":81
            }}}),
            json!({"type":"PipeWire:Interface:Client","id":71,"info":{"props":{
                "pipewire.sec.pid":31,"pipewire.sec.uid":1000
            }}}),
            json!({"type":"PipeWire:Interface:Client","id":81,"info":{"props":{
                "pipewire.sec.pid":31,"pipewire.sec.uid":1000
            }}}),
        ]);
        let selected = || {
            crate::audio_sinks_cli::observe_graph(&graph, &sysfs.0)
                .unwrap()
                .sinks
                .into_iter()
                .find(|sink| sink.serial == 72)
                .unwrap()
                .usb
                .unwrap()
                .parent
        };
        let original = selected();
        assert!(check_usb_scope(&graph, &sysfs.0, &original, 8, 72).is_ok());

        fs::rename(&usb, usb.with_file_name("previous-3-2")).unwrap();
        assert!(check_usb_scope(&graph, &sysfs.0, &original, 8, 72).is_err());
        make_usb();
        let replacement = selected();
        assert_ne!(replacement.generation, original.generation);
        assert!(check_usb_scope(&graph, &sysfs.0, &original, 8, 72).is_err());
        assert!(check_usb_scope(&graph, &sysfs.0, &replacement, 8, 72).is_ok());
    }

    #[test]
    fn applying_a_route_requires_explicit_consent_and_an_unambiguous_serial() {
        let mut args = [
            "--target-serial",
            "72",
            "--target-cookie",
            "589294399",
            "--reference",
            "driver",
            "--gains",
            "gains",
        ]
        .map(std::ffi::OsString::from)
        .to_vec();
        assert!(parse(&args).is_none());
        args.push("--consent".into());
        assert_eq!(parse(&args).unwrap().serial, 72);
        assert_eq!(parse(&args).unwrap().cookie, 589294399);
        args.extend(["--target-serial".into(), "73".into()]);
        assert!(parse(&args).is_none());
    }

    #[test]
    fn leviathan_playback_requires_consent_and_a_valid_native_level() {
        let flags = [
            "--target-serial",
            "72",
            "--target-cookie",
            "8",
            "--dialogue-level",
            "100",
        ];
        let mut args = flags.map(std::ffi::OsString::from).to_vec();
        assert!(super::parse_leviathan(&args).is_none());
        args.push("--consent".into());
        let options = super::parse_leviathan(&args).unwrap();
        assert_eq!(
            (options.serial, options.cookie, options.level),
            (72, 8, Some(100))
        );
        args[5] = "off".into();
        assert_eq!(super::parse_leviathan(&args).unwrap().level, None);
        args[5] = "101".into();
        assert!(super::parse_leviathan(&args).is_none());
        args[5] = "50".into();
        args.extend(["--reference".into(), "speaker.json".into()]);
        assert!(super::parse_leviathan(&args).is_none());
        args.extend(["--gains".into(), "gains.json".into()]);
        let parsed = super::parse_leviathan(&args).unwrap();
        assert_eq!(
            parsed.equalizer,
            Some((
                std::path::Path::new("speaker.json"),
                std::path::Path::new("gains.json")
            ))
        );
        args.extend(["--reference".into(), "other.json".into()]);
        assert!(super::parse_leviathan(&args).is_none());
    }

    #[test]
    fn playback_routes_cannot_stack_on_the_same_sink() {
        let mut graph = observed_shape();
        graph.push(json!({"type":"PipeWire:Interface:Node", "info":{"props":{"node.link-group":"razinux.leviathan.stereo.72"}}}));
        assert!(route_target(&graph, 72, "razinux.blackshark.eq.72").is_err());
        let group = &mut graph.last_mut().unwrap()["info"]["props"]["node.link-group"];
        *group = json!("razinux.blackshark.eq.72");
        assert!(route_target(&graph, 72, "razinux.leviathan.stereo.72").is_err());
    }
}
