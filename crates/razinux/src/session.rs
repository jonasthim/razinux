//! Foreground per-user service controls. No authentication or hardware action.
use razinux_core::inventory::InventoryPhase;
use razinux_platform::foreground::{Control, Status};
use razinux_service::session::{Client, ForegroundSample, Server};
use std::io;
use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};
const USAGE: &str = "Usage: razinux service run|status|stop|inventory|rescan|audio-sinks|focused-profile|focused-wheel-browsing [--runtime-dir ABSOLUTE_PRIVATE_DIRECTORY] [--state-dir ABSOLUTE_PRIVATE_DIRECTORY] [--devices off|native]";
pub fn command(args: &[OsString]) -> ExitCode {
    let Some(mode) = args.first().filter(|m| {
        matches!(
            m.to_str(),
            Some(
                "run"
                    | "status"
                    | "stop"
                    | "inventory"
                    | "rescan"
                    | "audio-sinks"
                    | "focused-profile"
                    | "focused-wheel-browsing"
            )
        )
    }) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let mut runtime = None;
    let mut state = None;
    let mut devices = None;
    let mut flags = args[1..].chunks_exact(2);
    for pair in &mut flags {
        if pair[0] == "--runtime-dir" && runtime.is_none() {
            runtime = Some(PathBuf::from(&pair[1]));
        } else if pair[0] == "--state-dir" && state.is_none() && mode == "run" {
            state = Some(PathBuf::from(&pair[1]));
        } else if pair[0] == "--devices" && devices.is_none() && mode == "run" {
            devices = match pair[1].to_str() {
                Some("off") => Some(false),
                Some("native") => Some(true),
                _ => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            };
        } else {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    if !flags.remainder().is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let Some(runtime) = runtime.or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
    else {
        eprintln!(
            "XDG_RUNTIME_DIR is not set. Start from an active user session or provide a private --runtime-dir."
        );
        return ExitCode::FAILURE;
    };
    let result = (|| {
        if mode == "run" {
            let state = match state {
                Some(p) => p,
                None => razinux_service::session::state::default_directory()?,
            };
            if razinux_platform::hid::current_user_id() == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Run the session service as your ordinary desktop user",
                ));
            }
            let mut foreground = Control::default();
            let mut server =
                Server::bind_state(&runtime, &state)?.with_foreground_reader(move |enabled| {
                    foreground.update(enabled);
                    match foreground.status() {
                        Status::Starting => ForegroundSample::Waiting,
                        Status::Unavailable => ForegroundSample::Unavailable,
                        Status::Observed(current) => {
                            ForegroundSample::Focused(current.window_class)
                        }
                    }
                })?;
            server = server
                .with_equalizer_route(crate::resident_equalizer::run)
                .with_leviathan_stereo_route(crate::resident_equalizer::run_leviathan);
            server = server.with_recording(std::sync::Arc::new(
                razinux::resident_recording::NativeProvider::new(&crate::worker_executable()?)?,
            ));
            if devices.unwrap_or(false) {
                server = server.with_audio_playback_reader(crate::audio_sinks_cli::observe);
                let pool = razinux_service::isolated_worker::WorkerPool::new(16)?;
                let dpi_pool = pool.clone();
                let dpi_runtime = crate::diagnostics::device_lock_directory();
                let lighting_pool = pool.clone();
                let lighting_runtime = dpi_runtime.clone();
                server = server.with_naga_lighting_reader(move |connection, cancel| {
                    crate::device_worker::read_mouse_lighting(
                        &lighting_pool,
                        connection,
                        &lighting_runtime,
                        cancel,
                    )
                });
                let effects_pool = pool.clone();
                let effects_runtime = dpi_runtime.clone();
                server = server.with_naga_effects_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_effects(
                        &effects_pool,
                        connection,
                        &effects_runtime,
                        cancel,
                    )
                });
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                {
                    let wheel_pool = pool.clone();
                    let wheel_runtime = dpi_runtime.clone();
                    server =
                        server.with_wheel_lighting_trial(move |connection, request, cancel| {
                            crate::device_worker::run_wheel_lighting_trial(
                                &wheel_pool,
                                connection,
                                &wheel_runtime,
                                request,
                                cancel,
                            )
                        });
                }
                let sensor_pool = pool.clone();
                let sensor_runtime = dpi_runtime.clone();
                server = server.with_naga_sensor_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_sensor(
                        &sensor_pool,
                        connection,
                        &sensor_runtime,
                        cancel,
                    )
                });
                let button_pool = pool.clone();
                let button_runtime = dpi_runtime.clone();
                server = server.with_naga_button_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_buttons(
                        &button_pool,
                        connection,
                        &button_runtime,
                        cancel,
                    )
                });
                #[cfg(feature = "viper-button-read-lab")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_viper_button_reader(move |connection, cancel| {
                        crate::device_worker::read_viper_buttons(
                            &pool, connection, &runtime, cancel,
                        )
                    });
                }
                #[cfg(feature = "viper-button-write-lab")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_viper_button_applier(move |connection, edit, cancel| {
                        crate::device_worker::apply_viper_button(
                            &pool, connection, &runtime, edit, cancel,
                        )
                    });
                }
                let sideplate_pool = pool.clone();
                let sideplate_runtime = dpi_runtime.clone();
                server = server.with_naga_sideplate_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_sideplate(
                        &sideplate_pool,
                        connection,
                        &sideplate_runtime,
                        cancel,
                    )
                });
                let receiver_pool = pool.clone();
                let receiver_runtime = dpi_runtime.clone();
                server = server.with_naga_receiver_link_reader(move |connection, read, cancel| {
                    crate::device_worker::read_naga_receiver_link(
                        &receiver_pool,
                        connection,
                        &receiver_runtime,
                        read,
                        cancel,
                    )
                });
                let identity_pool = pool.clone();
                let identity_runtime = dpi_runtime.clone();
                server = server.with_naga_identity_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_identity(
                        &identity_pool,
                        connection,
                        &identity_runtime,
                        cancel,
                    )
                });
                let comparison_pool = pool.clone();
                let comparison_runtime = dpi_runtime.clone();
                server = server.with_naga_connection_reader(move |wired, receiver, cancel| {
                    crate::device_worker::read_naga_connections(
                        &comparison_pool,
                        wired,
                        receiver,
                        &comparison_runtime,
                        cancel,
                    )
                });
                let battery_pool = pool.clone();
                let battery_runtime = dpi_runtime.clone();
                server = server.with_naga_battery_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_battery(
                        &battery_pool,
                        connection,
                        &battery_runtime,
                        cancel,
                    )
                });
                let power_pool = pool.clone();
                let power_runtime = dpi_runtime.clone();
                server = server.with_naga_power_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_power(
                        &power_pool,
                        connection,
                        &power_runtime,
                        cancel,
                    )
                });
                let onboard_pool = pool.clone();
                let onboard_runtime = dpi_runtime.clone();
                server = server.with_naga_onboard_reader(move |connection, cancel| {
                    crate::device_worker::read_naga_onboard(
                        &onboard_pool,
                        connection,
                        &onboard_runtime,
                        cancel,
                    )
                });
                #[cfg(feature = "naga-lighting-editor")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_lighting_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_mouse_lighting(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                #[cfg(feature = "naga-lighting-editor")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_lighting_previewer(move |connection, effect, cancel| {
                        crate::device_worker::preview_naga_lighting(
                            &pool, connection, &runtime, effect, cancel,
                        )
                    });
                }
                #[cfg(any(
                    feature = "naga-dpi-write-lab",
                    feature = "viper-dpi-write-lab",
                    feature = "naga-dpi-wired"
                ))]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_dpi_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_mouse_dpi(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                #[cfg(feature = "naga-onboard-profile-write-lab")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_onboard_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_naga_onboard(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_polling_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_mouse_polling(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                #[cfg(any(
                    feature = "naga-side-button-write-lab",
                    feature = "naga-side-button-wired-trial"
                ))]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_side_button_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_naga_side_button(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_keyboard_slot_lab(move |connection, request, cancel| {
                        crate::device_worker::keyboard::for_connection(
                            &pool, connection, &runtime, request, cancel,
                        )
                    });
                }
                #[cfg(feature = "naga-power-write-lab")]
                {
                    let pool = pool.clone();
                    let runtime = dpi_runtime.clone();
                    server = server.with_power_applier(move |connection, draft, cancel| {
                        crate::device_worker::apply_naga_power(
                            &pool, connection, &runtime, draft, cancel,
                        )
                    });
                }
                server = server.with_dpi_reader(move |connection, cancel| {
                    crate::device_worker::read_mouse_dpi(
                        &dpi_pool,
                        connection,
                        &dpi_runtime,
                        cancel,
                    )
                });
                let monitor = razinux_service::inventory::Monitor::start(
                    move |cancel: &std::sync::atomic::AtomicBool| {
                        crate::device_worker::capture_inventory(&pool, cancel)
                    },
                    std::time::Duration::from_secs(2),
                )?;
                server = server.with_inventory(monitor);
            }
            let server = crate::resident_playback::configure(server)?;
            #[cfg(feature = "x11-text-paste-lab")]
            let server = crate::resident_text::configure(server)?;
            return server.run();
        }
        let mut c = Client::connect(&runtime)?;
        if mode == "status" {
            let s = c.status()?;
            println!(
                "Instance: {}\nWorkspace: {}\nDevice control: {}",
                s.instance,
                if s.workspace_ready {
                    "connected"
                } else {
                    "not connected"
                },
                if s.device_control_ready {
                    "connected"
                } else {
                    "not connected"
                }
            );
            println!("Inventory: {}", phase(s.inventory.phase));
            if let Some(error) = s.inventory.error {
                println!("Inventory error: {error:?}");
            }
            Ok(())
        } else if mode == "inventory" {
            let view = c.load_inventory()?;
            println!("Inventory: {}", phase(view.status.phase));
            if let Some(error) = &view.status.error {
                println!("Inventory error: {error:?}");
            }
            if view.status.phase == InventoryPhase::Ready {
                crate::diagnostics::write_hid_inventory(
                    &mut std::io::stdout().lock(),
                    &view.endpoints,
                )?;
                Ok(())
            } else {
                if view.status.observed_ago_ms.is_some() {
                    println!("Last successful observation (cached):");
                    if view.endpoints.is_empty() {
                        println!("The last successful metadata observation was empty.");
                    } else {
                        crate::diagnostics::write_hid_inventory(
                            &mut std::io::stdout().lock(),
                            &view.endpoints,
                        )?;
                    }
                }
                Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    "Device inventory is not ready",
                ))
            }
        } else if mode == "rescan" {
            c.refresh_inventory()?;
            println!("Inventory refresh queued.");
            Ok(())
        } else if mode == "focused-profile" {
            println!(
                "{}",
                serde_json::to_string_pretty(&c.observe_foreground_profile(None)?)?
            );
            Ok(())
        } else if mode == "focused-wheel-browsing" {
            let observation = c.observe_foreground_wheel_browsing(None)?;
            println!("{}", serde_json::to_string_pretty(&observation)?);
            Ok(())
        } else if mode == "audio-sinks" {
            let observation = c.observe_audio_playback()?;
            println!("{}", serde_json::to_string_pretty(&observation)?);
            Ok(())
        } else {
            c.shutdown()?;
            println!("Shutdown accepted.");
            Ok(())
        }
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!(
                "Session service: {}",
                e.to_string().chars().take(4096).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}

fn phase(phase: InventoryPhase) -> &'static str {
    match phase {
        InventoryPhase::Disabled => "disabled",
        InventoryPhase::Pending => "pending",
        InventoryPhase::Ready => "ready",
        InventoryPhase::Unavailable => "unavailable",
    }
}
