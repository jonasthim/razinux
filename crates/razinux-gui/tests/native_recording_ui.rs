use eframe::egui::{self, Event as Input, Id, Key, Modifiers, Pos2};
use razinux_core::{
    ProfileId,
    recording::{RecordingSource, StopTrigger},
};
use razinux_gui::{
    app::DesktopApp,
    recording_control::Control,
    recording_io::{Command, Event, RecordingIo},
    ui::{
        screens::macros::recording::{self, Action},
        theme,
    },
};

struct Idle;
impl RecordingIo for Idle {
    fn command(&mut self, _: Command) -> Result<(), String> {
        Ok(())
    }
    fn poll(&mut self) -> Option<Event> {
        None
    }
}
fn control() -> Control {
    let mut c = Control::new(Box::new(Idle), false);
    c.loading = false;
    c.sources = vec![RecordingSource {
        id: ProfileId::new_v4(),
        path: b"/dev/input/event-test".to_vec(),
        name: Some(b"Authored source".to_vec()),
    }];
    c
}
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    ctx
}
#[derive(Default)]
struct View {
    labels: Vec<String>,
    start_disabled: Option<bool>,
    consent: Option<(String, Pos2)>,
    action: Option<Action>,
    bounds: Vec<(String, egui::Rect)>,
}
fn frame(
    ctx: &egui::Context,
    c: &mut Control,
    events: Vec<Input>,
    interactive: bool,
    focus: bool,
) -> View {
    let mut v = View::default();
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                theme::WINDOW_SIZE.into(),
            )),
            focused: true,
            events,
            ..Default::default()
        },
        |ui| {
            v.action = recording::show(ui, c, interactive, focus);
        },
    );
    if let Some(tree) = out.platform_output.accesskit_update.as_ref() {
        for (_, n) in &tree.nodes {
            if let Some(label) = n.label().or(n.value()) {
                v.labels.push(label.to_owned());
                if let Some(b) = n.bounds() {
                    v.bounds.push((
                        label.to_owned(),
                        egui::Rect::from_min_max(
                            Pos2::new(b.x0 as f32, b.y0 as f32),
                            Pos2::new(b.x1 as f32, b.y1 as f32),
                        ),
                    ));
                }
                if label == "Start recording" {
                    v.start_disabled = Some(n.is_disabled());
                }
                if label == "I consent to record global input from the selected source."
                    && let Some(b) = n.bounds()
                {
                    v.consent = Some((
                        format!("{:?}", n.toggled()),
                        Pos2::new(((b.x0 + b.x1) / 2.) as f32, ((b.y0 + b.y1) / 2.) as f32),
                    ));
                }
            }
        }
    }
    out.textures_delta.clear();
    v
}
fn settled(ctx: &egui::Context, c: &mut Control) -> View {
    let mut v = View::default();
    for _ in 0..3 {
        v = frame(ctx, c, vec![], true, false);
    }
    v
}
fn activate(ctx: &egui::Context, c: &mut Control, id: Id, interactive: bool) -> View {
    ctx.memory_mut(|m| m.request_focus(id));
    frame(
        ctx,
        c,
        vec![Input::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        interactive,
        false,
    )
}
#[test]
fn start_needs_current_selection_and_explicit_unchecked_consent() {
    let ctx = context();
    let mut c = control();
    let v = settled(&ctx, &mut c);
    assert_eq!(v.start_disabled, Some(true));
    assert!(!c.consent);
    c.select(c.sources[0].id).unwrap();
    assert_eq!(settled(&ctx, &mut c).start_disabled, Some(true));
    let v = settled(&ctx, &mut c);
    let (state, pos) = v
        .consent
        .expect("explicit consent checkbox must be accessible");
    assert!(state.contains("False"), "{state}");
    frame(
        &ctx,
        &mut c,
        vec![
            Input::PointerMoved(pos),
            Input::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        true,
        false,
    );
    frame(
        &ctx,
        &mut c,
        vec![Input::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        true,
        false,
    );
    assert!(c.consent);
    assert_eq!(settled(&ctx, &mut c).start_disabled, Some(false));
    assert_eq!(
        activate(&ctx, &mut c, Id::unique("native-recording-start"), true).action,
        Some(Action::Start)
    );
    c.selected = Some(ProfileId::new_v4());
    assert_eq!(settled(&ctx, &mut c).start_disabled, Some(true));
}
#[test]
fn source_labels_preserve_raw_bytes_and_selection_uses_uuid() {
    let ctx = context();
    let mut c = control();
    let first = c.sources[0].id;
    let second = ProfileId::new_v4();
    c.sources[0].name = Some(b"same\n\\\xff".to_vec());
    c.sources[0].path = b"/dev/input/event\xff".to_vec();
    c.sources.push(RecordingSource {
        id: second,
        name: Some(b"same\n\\\xff".to_vec()),
        path: b"/dev/input/event\\xff".to_vec(),
    });
    c.select(first).unwrap();
    c.consent = true;
    let v = settled(&ctx, &mut c);
    for expected in [
        r"same\n\\\xff",
        r"/dev/input/event\xff",
        r"/dev/input/event\\xff",
    ] {
        assert!(
            v.labels.iter().any(|s| s == expected),
            "{expected}: {:?}",
            v.labels
        );
    }
    activate(
        &ctx,
        &mut c,
        Id::unique(("native-recording-source", second)),
        true,
    );
    assert_eq!(c.selected, Some(second));
    assert!(!c.consent);
}
#[test]
fn loading_empty_error_refresh_and_cancel_are_accessible_and_fail_closed() {
    let ctx = context();
    let mut c = control();
    c.loading = true;
    assert!(
        settled(&ctx, &mut c)
            .labels
            .iter()
            .any(|s| s == "Loading input sources…")
    );
    assert_eq!(settled(&ctx, &mut c).start_disabled, Some(true));
    c.loading = false;
    c.sources.clear();
    c.error = Some("catalogue failed\nwith detail".into());
    let v = settled(&ctx, &mut c);
    assert!(
        v.labels
            .iter()
            .any(|s| s == "No selectable sources. Refresh to observe input sources.")
    );
    assert!(
        v.labels
            .iter()
            .any(|s| s.contains("catalogue failed\\nwith detail"))
    );
    c.consent = true;
    assert_eq!(
        activate(&ctx, &mut c, Id::unique("native-recording-refresh"), true).action,
        Some(Action::Refresh)
    );
    assert!(!c.consent);
    frame(&ctx, &mut c, vec![], true, true);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("native-recording-cancel"))
    );
    assert_eq!(
        activate(&ctx, &mut c, Id::unique("native-recording-cancel"), true).action,
        Some(Action::Cancel)
    );
}
#[test]
fn global_scope_idle_wait_and_stop_semantics_are_explained_without_claiming_access() {
    let ctx = context();
    let mut c = control();
    let v = settled(&ctx, &mut c);
    for expected in [
        "Source selection expires; refresh the list if it clears.",
        "Global input may include sensitive keystrokes, even when Razinux is not focused.",
        "Recording waits for released keys and buttons and an idle source.",
        "The Stop button can also be recorded if it uses the selected source.",
    ] {
        assert!(
            v.labels.iter().any(|s| s == expected),
            "{expected}: {:?}",
            v.labels
        );
    }
    assert_eq!(c.stop, StopTrigger::External {});
    c.stop = StopTrigger::Key { code: 88 };
    assert!(
        settled(&ctx, &mut c)
            .labels
            .iter()
            .any(|s| s == "F12 ends recording on this source and is excluded from the macro.")
    );
    c.select(c.sources[0].id).unwrap();
    c.consent = true;
    frame(&ctx, &mut c, vec![], false, false);
    assert_eq!(
        activate(&ctx, &mut c, Id::unique("native-recording-start"), false).action,
        None
    );
}

#[test]
fn maximum_catalogue_scrolls_inside_a_viewport_bounded_modal() {
    let ctx = context();
    let mut c = control();
    c.sources = (0..256)
        .map(|i| {
            let mut path = format!("/dev/input/{i:03}-").into_bytes();
            path.resize(512, 0xff);
            RecordingSource {
                id: ProfileId::new_v4(),
                path,
                name: Some(vec![0xff; 256]),
            }
        })
        .collect();
    let v = settled(&ctx, &mut c);
    let viewport = egui::Rect::from_min_size(Pos2::ZERO, theme::WINDOW_SIZE.into());
    let modal = ctx
        .memory(|m| m.area_rect(Id::unique("native-recording-dialog")))
        .expect("modal bounds");
    eprintln!("native recording modal: {modal:?}; viewport: {viewport:?}");
    assert!(
        viewport.contains_rect(modal),
        "modal {modal:?} exceeds {viewport:?}"
    );
    for label in [
        "Record global input",
        "Refresh",
        "Cancel",
        "Start recording",
    ] {
        let r = v
            .bounds
            .iter()
            .find(|(s, _)| s == label)
            .map(|(_, r)| *r)
            .expect(label);
        assert!(modal.contains_rect(r), "{label}: {r:?} outside {modal:?}");
    }
    let first = v
        .bounds
        .iter()
        .find(|(s, _)| s.contains("\n/dev/input/000-"))
        .map(|(_, r)| *r)
        .expect("first source row");
    // The full first row exceeds the list viewport. Wheel over the top of the
    // source list, then verify its content moved without displacing actions.
    let pointer = Pos2::new(first.center().x, first.top() + theme::metrics::BUTTON_PAD_Y);
    frame(
        &ctx,
        &mut c,
        vec![
            Input::PointerMoved(pointer),
            Input::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0., -1_000_000.),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            },
        ],
        true,
        false,
    );
    let after = settled(&ctx, &mut c);
    let first_after = after
        .bounds
        .iter()
        .find(|(s, _)| s.contains("\n/dev/input/000-"))
        .map(|(_, r)| *r);
    assert!(
        first_after.is_none_or(|r| r.top() < first.top()),
        "source list did not scroll: {first:?} -> {first_after:?}"
    );
    for label in ["Refresh", "Cancel", "Start recording"] {
        let before = v.bounds.iter().find(|(s, _)| s == label).unwrap().1;
        let now = after.bounds.iter().find(|(s, _)| s == label).unwrap().1;
        assert_eq!(before, now, "scroll moved {label}");
    }
    assert_eq!(
        ctx.memory(|m| m.area_rect(Id::unique("native-recording-dialog"))),
        Some(modal)
    );
}

#[test]
fn keyboard_focus_brings_an_offscreen_uuid_row_into_the_source_view() {
    let ctx = context();
    let mut c = control();
    c.sources = (0..16)
        .map(|i| RecordingSource {
            id: ProfileId::new_v4(),
            name: Some(format!("Source {i}").into_bytes()),
            path: format!("/dev/input/focus-{i}").into_bytes(),
        })
        .collect();
    settled(&ctx, &mut c);
    let first = c.sources[0].id;
    let last = c.sources.last().unwrap().id;
    ctx.memory_mut(|m| m.request_focus(Id::unique(("native-recording-source", first))));
    frame(&ctx, &mut c, vec![], true, false);
    let mut v = View::default();
    for source in c.sources.clone().into_iter().skip(1) {
        frame(
            &ctx,
            &mut c,
            vec![Input::Key {
                key: Key::Tab,
                physical_key: Some(Key::Tab),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            true,
            false,
        );
        frame(
            &ctx,
            &mut c,
            vec![Input::Key {
                key: Key::Tab,
                physical_key: Some(Key::Tab),
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            true,
            false,
        );
        for _ in 0..30 {
            v = frame(&ctx, &mut c, vec![], true, false);
        }
        assert_eq!(
            ctx.memory(|m| m.focused()),
            Some(Id::unique(("native-recording-source", source.id)))
        );
    }
    let row = v
        .bounds
        .iter()
        .find(|(s, _)| s.contains("\n/dev/input/focus-15"))
        .expect("focused source must retain its accessible label")
        .1;
    let heading = v
        .bounds
        .iter()
        .find(|(s, _)| s == "Input source")
        .unwrap()
        .1;
    let following = v
        .bounds
        .iter()
        .find(|(s, _)| s == "Source selection expires; refresh the list if it clears.")
        .unwrap()
        .1;
    assert!(
        row.top() >= heading.bottom() && row.bottom() <= following.top(),
        "focused row {row:?} outside source viewport {heading:?} .. {following:?}"
    );
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique(("native-recording-source", last)))
    );
    assert_eq!(c.selected, None, "focus alone must not select or consent");
    assert!(!c.consent);
}
