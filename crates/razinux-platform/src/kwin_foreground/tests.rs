use super::*;
use razinux_core::{
    ProfileId,
    workspace::{AppRule, SavedProfile, Workspace},
};
use std::{process::Command, time::Instant};

#[test]
fn foreground_records_keep_exact_classes_and_clear_unusable_values() {
    assert_eq!(
        parse_sample("17\nExample.Game_42").unwrap(),
        Foreground {
            sequence: 17,
            window_class: Some("Example.Game_42".into()),
        }
    );
    for unusable in ["18\n", "19\n  ", "20\nGame\nName"] {
        assert_eq!(parse_sample(unusable).unwrap().window_class, None);
    }
    assert!(parse_sample("0\nForbiddenSequence").is_err());
    assert!(parse_sample("InvalidSequence\nExample.Game").is_err());
}

fn run(name: &str, args: &[&str]) -> String {
    let output = Command::new(name).args(args).output().unwrap();
    assert!(output.status.success(), "{name} {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn wait_for_window(pattern: &str) -> String {
    for _ in 0..50 {
        let output = Command::new("kdotool")
            .args(["search", "--name", pattern])
            .output()
            .unwrap();
        if output.status.success() && !output.stdout.is_empty() {
            return String::from_utf8(output.stdout).unwrap().trim().to_owned();
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    panic!("Synthetic window did not appear: {pattern}");
}

async fn wait_for_class(monitor: &KwinForeground, class: Option<&str>) -> Foreground {
    for _ in 0..60 {
        if let Some(sample) = monitor.snapshot().await.unwrap()
            && sample.window_class.as_deref() == class
        {
            return sample;
        }
        async_io::Timer::after(Duration::from_millis(40)).await;
    }
    panic!(
        "Expected {class:?}; last observation {:?}",
        monitor.snapshot().await
    );
}

fn rule(label: &str, window_class: &str, profile: ProfileId) -> AppRule {
    AppRule {
        id: ProfileId::new_v4(),
        label: label.to_owned(),
        window_class: window_class.to_owned(),
        profile,
        enabled: true,
    }
}

fn profile(id: ProfileId, name: &str) -> SavedProfile {
    SavedProfile {
        id,
        name: name.to_owned(),
        description: String::new(),
        devices: Default::default(),
        device_names: Default::default(),
        imported_keyboards: Default::default(),
        imported_headsets: Default::default(),
        imported_mats: Default::default(),
        imported_mice: Default::default(),
        mouse_macros: Default::default(),
        mouse_keys: Default::default(),
        mouse_buttons: Default::default(),
        mouse_layer_triggers: Default::default(),
    }
}

#[test]
#[ignore = "requires a disposable private KWin display, bus and synthetic native/XWayland fixtures"]
fn private_kwin_observations_resolve_rules_and_restart_with_a_snapshot() {
    assert_eq!(
        std::env::var("RAZINUX_KWIN_FIXTURE").as_deref(),
        Ok("private-kwin-foreground")
    );
    assert_eq!(
        std::env::var("WAYLAND_DISPLAY").as_deref(),
        Ok("rzpick-private")
    );
    assert!(
        std::env::var("DBUS_SESSION_BUS_ADDRESS")
            .unwrap()
            .starts_with("unix:path=/tmp/")
    );
    let native = wait_for_window(r"^org\.razinux\.FocusAlpha$");
    let xwayland = wait_for_window("^Razinux private XWayland picker fixture$");
    let x_id = std::env::var("RAZINUX_KWIN_FIXTURE_XID").unwrap();
    let x_pid = std::env::var("RAZINUX_KWIN_FIXTURE_XPID").unwrap();
    let native_pid = std::env::var("RAZINUX_KWIN_FIXTURE_NATIVEPID").unwrap();

    let base = ProfileId::new_v4();
    let editor = ProfileId::new_v4();
    let game = ProfileId::new_v4();
    let workspace = Workspace {
        profiles: vec![
            profile(base, "Desktop"),
            profile(editor, "Editor"),
            profile(game, "Game"),
        ],
        rules: vec![
            rule("Native fixture", "org.razinux.FocusAlpha", editor),
            rule("XWayland fixture", "RazinuxPickerXClass", game),
        ],
        active_profile: Some(base),
        fallback_profile: Some(base),
        app_switching: true,
        ..Default::default()
    };
    workspace.validate().unwrap();
    let fixture_state =
        std::env::temp_dir().join(format!("razinux-foreground-{}", ProfileId::new_v4()));
    DirBuilder::new()
        .mode(0o700)
        .create(&fixture_state)
        .unwrap();
    let state_path = fixture_state.join("workspace.sqlite3");
    let mut store = razinux_service::workspace_repository::Repository::open(&state_path).unwrap();
    let saved = store.save(None, &workspace).unwrap();
    let previous_bytes = fs::read(&state_path).unwrap();
    run("kdotool", &["windowactivate", &native]);
    futures_lite::future::block_on(async {
        let monitor = KwinForeground::start().await.unwrap();
        let initial = wait_for_class(&monitor, Some("org.razinux.FocusAlpha")).await;
        assert_eq!(initial.sequence, 1);
        assert_eq!(
            workspace.profile_for_foreground(initial.window_class.as_deref()),
            Ok(Some(editor))
        );

        let other_client = Connection::session().await.unwrap();
        let pretend = Proxy::new(
            &other_client,
            monitor.bus.unique_name().unwrap().clone(),
            RECEIVER,
            "org.razinux.Foreground1",
        )
        .await
        .unwrap();
        let denied = pretend
            .call::<_, _, ()>("Observe", &("99\nImpostor",))
            .await
            .unwrap_err();
        assert!(
            matches!(denied, zbus::Error::MethodError(name, ..) if name.as_str() == "org.freedesktop.DBus.Error.AccessDenied")
        );
        assert_eq!(monitor.snapshot().await.unwrap(), Some(initial));

        run("kdotool", &["windowactivate", &xwayland]);
        let observed = wait_for_class(&monitor, Some("RazinuxPickerXClass")).await;
        assert_eq!(
            workspace.profile_for_foreground(observed.window_class.as_deref()),
            Ok(Some(game))
        );
        run("/ev/set-class", &[&x_id]);
        let renamed = wait_for_class(&monitor, Some("RazinuxPickerRenamedClass")).await;
        assert_eq!(run("kdotool", &["getactivewindow"]), xwayland);
        assert_eq!(
            workspace.profile_for_foreground(renamed.window_class.as_deref()),
            Ok(Some(base))
        );

        let old_script_name = monitor.script_name.clone();
        let owner = monitor.receiver.owner.clone();
        monitor.stop().await.unwrap();
        let compositor = Proxy::new(&other_client, owner, "/Scripting", SCRIPTING)
            .await
            .unwrap();
        assert!(
            !compositor
                .call::<_, _, bool>("isScriptLoaded", &(&old_script_name,))
                .await
                .unwrap()
        );

        let abandoned = KwinForeground::start().await.unwrap();
        wait_for_class(&abandoned, Some("RazinuxPickerRenamedClass")).await;
        let abandoned_script = abandoned.script_name.clone();
        abandoned.bus.close().await.unwrap();
        run("kdotool", &["windowactivate", &native]);
        let deadline = Instant::now() + Duration::from_secs(5);
        while compositor
            .call::<_, _, bool>("isScriptLoaded", &(&abandoned_script,))
            .await
            .unwrap()
        {
            assert!(
                Instant::now() < deadline,
                "abandoned script remained loaded"
            );
            async_io::Timer::after(Duration::from_millis(50)).await;
        }
        run("kdotool", &["windowactivate", &xwayland]);
        let restarted = KwinForeground::start().await.unwrap();
        let initial_again = wait_for_class(&restarted, Some("RazinuxPickerRenamedClass")).await;
        assert_eq!(initial_again.sequence, 1);
        run("kill", &["-TERM", &x_pid]);
        wait_for_class(&restarted, Some("org.razinux.FocusAlpha")).await;
        run("kill", &["-TERM", &native_pid]);
        let no_window = wait_for_class(&restarted, None).await;
        assert_eq!(
            workspace.profile_for_foreground(no_window.window_class.as_deref()),
            Ok(Some(base))
        );
        restarted.stop().await.unwrap();
        assert_eq!(workspace, saved.workspace);
        let current = store.load().unwrap().unwrap();
        assert_eq!(current.generation, saved.generation);
        assert_eq!(current.workspace, saved.workspace);
        assert_eq!(fs::read(&state_path).unwrap(), previous_bytes);
    });
    drop(store);
    fs::remove_dir_all(fixture_state).unwrap();
}
