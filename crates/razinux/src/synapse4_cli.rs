use razinux_core::{
    device::DeviceId,
    synapse4::{MAX_FILE_BYTES, MouseProfileImport, Synapse4File},
    workspace::{Macro, ProfileBundle, Workspace, WorkspaceEdit},
};
use razinux_service::{
    session::Client,
    workspace_repository::{MAX_DOCUMENT, decode_profile, encode_profile},
};
use rustix::fs::{Mode, OFlags};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

pub(super) fn command(args: &[OsString]) -> ExitCode {
    let (path, huntsman_actuation) = match args {
        [path] => (path, false),
        [path, flag] if flag == "--huntsman-actuation" => (path, true),
        _ => {
            eprintln!("Usage: razinux inspect-synapse4 PATH [--huntsman-actuation]");
            return ExitCode::from(2);
        }
    };
    match inspect(
        Path::new(path),
        &mut io::stdout().lock(),
        huntsman_actuation,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cannot inspect Synapse 4 profile file: {error}");
            ExitCode::FAILURE
        }
    }
}

fn inspect(path: &Path, output: &mut impl Write, huntsman_actuation: bool) -> io::Result<()> {
    let observed = Synapse4File::from_bytes(&read_file(path, MAX_FILE_BYTES)?)?;
    if huntsman_actuation {
        serde_json::to_writer_pretty(&mut *output, &observed.inspect_huntsman_actuation()?)?;
    } else {
        serde_json::to_writer_pretty(&mut *output, &observed)?;
    }
    writeln!(output)
}

pub(super) fn prepare_naga(args: &[OsString]) -> ExitCode {
    let with_macros = args.last().is_some_and(|flag| flag == "--with-macros");
    let positionals = if with_macros {
        &args[..args.len() - 1]
    } else {
        args
    };
    let (source, number, target) = match positionals {
        [source, number] => (source, number, None),
        [source, number, template, device] => (source, number, Some((template, device))),
        _ => {
            eprintln!(
                "Usage: razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER [TEMPLATE DEVICE_ID] [--with-macros]"
            );
            return ExitCode::from(2);
        }
    };
    let Some(index) = one_based_index(number) else {
        eprintln!("Choose a profile number starting at 1");
        return ExitCode::from(2);
    };
    let target = match target {
        Some((template, device)) => {
            let Some(device) = device
                .to_str()
                .and_then(|value| value.parse::<DeviceId>().ok())
            else {
                eprintln!("Enter the template device UUID");
                return ExitCode::from(2);
            };
            Some((template, device))
        }
        None => None,
    };
    let result = (|| {
        let file = Synapse4File::from_bytes(&read_file(Path::new(source), MAX_FILE_BYTES)?)?;
        let draft = match target {
            Some((template, device)) => {
                let template = decode_profile(&read_file(Path::new(template), MAX_DOCUMENT)?)
                    .map_err(io::Error::other)?;
                if with_macros {
                    file.draft_naga_wired_profile_with_macros(index, device, template)?
                } else {
                    file.draft_naga_wired_profile(index, device, template)?
                }
            }
            None => file.draft_unbound_naga_wired_profile(index, with_macros)?,
        };
        let bytes = encode_profile(&draft).map_err(io::Error::other)?;
        io::stdout().lock().write_all(&bytes)
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Cannot prepare Naga Pro profile: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

pub(super) fn prepare_viper_mini(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "viper-mini",
        "Viper Mini",
        |file, index| {
            file.draft_viper_mini_profile_report(index)
                .map(report_mouse_import)
        },
        None,
    )
}

pub(super) fn prepare_basilisk_v3(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "basilisk-v3",
        "Basilisk V3",
        |file, index| {
            file.draft_basilisk_v3_profile_report(index)
                .map(report_mouse_import)
        },
        None,
    )
}

fn report_mouse_import(import: MouseProfileImport) -> ProfileBundle {
    if import.skipped_macro_assignments > 0 {
        eprintln!(
            "Skipped {} macro assignments",
            import.skipped_macro_assignments
        );
    }
    import.bundle
}

pub(super) fn prepare_cobra_pro(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "cobra-pro",
        "Cobra Pro",
        Synapse4File::draft_cobra_pro_profile,
        Some(Synapse4File::draft_cobra_pro_profile_with_macros),
    )
}

pub(super) fn prepare_viper_v3_pro(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "viper-v3-pro",
        "Viper V3 Pro",
        |file, index| {
            file.draft_viper_v3_pro_profile_report(index)
                .map(report_mouse_import)
        },
        None,
    )
}

pub(super) fn prepare_deathadder_v3_pro(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "deathadder-v3-pro",
        "DeathAdder V3 Pro",
        |file, index| {
            file.draft_deathadder_v3_pro_profile_report(index)
                .map(report_mouse_import)
        },
        None,
    )
}

pub(super) fn prepare_naga_v2_pro(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "naga-v2-pro",
        "Naga V2 Pro",
        |file, index| {
            let import = file.draft_naga_v2_pro_profile(index)?;
            if import.skipped_button_assignments > 0 {
                eprintln!(
                    "Skipped {} button assignments",
                    import.skipped_button_assignments
                );
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_legacy_pro_mouse(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "legacy-pro-mouse",
        "Naga Trinity, Viper Ultimate, DeathAdder V2 Pro, Viper V2 Pro, Basilisk V3 Pro or Basilisk V3 X HyperSpeed",
        |file, index| {
            let import = file.draft_legacy_pro_mouse_profile(index)?;
            if import.skipped_button_assignments > 0 {
                eprintln!(
                    "Skipped {} button assignments",
                    import.skipped_button_assignments
                );
            }
            if import.skipped_macro_assignments > 0 {
                eprintln!(
                    "Skipped {} macro assignments",
                    import.skipped_macro_assignments
                );
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_hyperspeed_mouse(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "hyperspeed-mouse",
        "Naga V2 HyperSpeed or Orochi V2",
        |file, index| {
            let import = file.draft_hyperspeed_mouse_profile(index)?;
            if import.skipped_button_assignments > 0 {
                eprintln!(
                    "Skipped {} button assignments",
                    import.skipped_button_assignments
                );
            }
            if import.skipped_macro_assignments > 0 {
                eprintln!(
                    "Skipped {} macro assignments",
                    import.skipped_macro_assignments
                );
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_deathadder_v3_hyperspeed(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "deathadder-v3-hyperspeed",
        "DeathAdder V3 HyperSpeed",
        |file, index| {
            let import = file.draft_deathadder_v3_hyperspeed_profile(index)?;
            if import.skipped_assignments > 0 {
                eprintln!("Skipped {} button assignments", import.skipped_assignments);
            }
            if import.skipped_macro_assignments > 0 {
                eprintln!(
                    "Skipped {} macro assignments",
                    import.skipped_macro_assignments
                );
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_keyboard_family(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "digital-keyboard",
        "BlackWidow V3, V3 Mini HyperSpeed, V3 Pro, V4 X, V4 75% or DeathStalker V2",
        |file, index| {
            let import = file.draft_digital_keyboard_family_profile(index)?;
            if import.skipped_assignments > 0 {
                eprintln!("Skipped {} key assignments", import.skipped_assignments);
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_blackwidow_v4(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "blackwidow-v4",
        "BlackWidow V4",
        |file, index| {
            let import = file.draft_blackwidow_v4_profile(index)?;
            if import.skipped_assignments > 0 {
                eprintln!("Skipped {} key assignments", import.skipped_assignments);
            }
            Ok(import.bundle)
        },
        None,
    )
}

pub(super) fn prepare_mousemat(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "mousemat",
        "Mouse mat",
        Synapse4File::draft_mat_profile,
        None,
    )
}

pub(super) fn prepare_headset(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "headset",
        "Headset",
        Synapse4File::draft_headset_profile,
        None,
    )
}

pub(super) fn prepare_huntsman_v3_pro(args: &[OsString]) -> ExitCode {
    prepare_profile(
        args,
        "huntsman-v3-pro",
        "Huntsman V3 Pro",
        |file, index| {
            let import = file.draft_huntsman_profile_report(index)?;
            if import.skipped_key_assignments > 0 {
                eprintln!("Skipped {} key assignments", import.skipped_key_assignments);
            }
            if import.skipped_macro_assignments > 0 {
                eprintln!(
                    "Skipped {} macro assignments",
                    import.skipped_macro_assignments
                );
            }
            Ok(import.bundle)
        },
        None,
    )
}

type PrepareProfile =
    fn(&Synapse4File, usize) -> io::Result<razinux_core::workspace::ProfileBundle>;

fn prepare_profile(
    args: &[OsString],
    command: &str,
    name: &str,
    prepare: PrepareProfile,
    with_macros: Option<PrepareProfile>,
) -> ExitCode {
    let (args, prepare) = match (args, with_macros) {
        ([args @ .., flag], Some(prepare)) if flag == "--with-macros" => (args, prepare),
        _ => (args, prepare),
    };
    let [source, number] = args else {
        let option = with_macros.map_or("", |_| " [--with-macros]");
        eprintln!("Usage: razinux prepare-synapse4-{command} SOURCE PROFILE_NUMBER{option}");
        return ExitCode::from(2);
    };
    let Some(index) = one_based_index(number) else {
        eprintln!("Choose a profile number starting at 1");
        return ExitCode::from(2);
    };
    let result = (|| {
        let file = Synapse4File::from_bytes(&read_file(Path::new(source), MAX_FILE_BYTES)?)?;
        let draft = prepare(&file, index)?;
        let bytes = encode_profile(&draft).map_err(io::Error::other)?;
        io::stdout().lock().write_all(&bytes)
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Cannot prepare {name} profile: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

pub(super) fn import_macro(args: &[OsString]) -> ExitCode {
    let (source, number, runtime) = match args {
        [source, number] => (
            source,
            number,
            env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
        ),
        [source, number, flag, runtime] if flag == "--runtime-dir" => {
            (source, number, Some(PathBuf::from(runtime)))
        }
        _ => {
            eprintln!(
                "Usage: razinux import-synapse4-macro SOURCE MACRO_NUMBER [--runtime-dir PATH]"
            );
            return ExitCode::from(2);
        }
    };
    let Some(index) = one_based_index(number) else {
        eprintln!("Choose a macro number starting at 1");
        return ExitCode::from(2);
    };
    let Some(runtime) = runtime else {
        eprintln!("Set XDG_RUNTIME_DIR or provide --runtime-dir.");
        return ExitCode::FAILURE;
    };
    match save_macro(Path::new(source), index, &runtime) {
        Ok(draft) => {
            println!(
                "Imported macro {} with {} steps.",
                draft.name,
                draft.steps.len()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "Cannot import Synapse 4 macro: {}",
                error.to_string().escape_debug()
            );
            ExitCode::FAILURE
        }
    }
}

fn save_macro(source: &Path, index: usize, runtime: &Path) -> io::Result<Macro> {
    let source = Synapse4File::from_bytes(&read_file(source, MAX_FILE_BYTES)?)?;
    let draft = source.draft_standard_macro(index)?;
    let mut client = Client::connect(runtime)?;
    let (expected, mut workspace) = client.load_workspace()?.map_or_else(
        || (None, Workspace::default()),
        |snapshot| (Some(snapshot.generation), snapshot.workspace),
    );
    workspace
        .edit(WorkspaceEdit::PutMacro(draft.clone()))
        .map_err(io::Error::other)?;
    client.save_workspace(expected, &workspace)?;
    Ok(draft)
}

fn one_based_index(number: &OsStr) -> Option<usize> {
    number.to_str()?.parse::<usize>().ok()?.checked_sub(1)
}

fn read_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::from(rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}
