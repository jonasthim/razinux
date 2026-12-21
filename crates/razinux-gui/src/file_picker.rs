//! Cancellable XDG portal file selection, independent of the paint thread.
//! Protocol: flatpak.github.io/xdg-desktop-portal/docs/
use futures_lite::{StreamExt, future};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    time::Duration,
};
use zbus::{
    Connection, Proxy,
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};
const DESTINATION: &str = "org.freedesktop.portal.Desktop";
const ROOT: &str = "/org/freedesktop/portal/desktop";
#[derive(Clone, Debug)]
pub enum Selection {
    Open,
    OpenLeviathanReference,
    OpenBlackSharkReference,
    Save(String),
    SaveCapture(String),
}
pub struct Picker {
    cancel: Arc<AtomicBool>,
    rx: Receiver<Result<Option<PathBuf>, String>>,
}
impl Picker {
    pub fn start(selection: Selection) -> Result<Self, String> {
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("razinux-file-picker".into())
            .spawn(move || {
                let result = future::block_on(async {
                    let connection = future::race(
                        async { Connection::session().await.map_err(|e| e.to_string()) },
                        async {
                            async_io::Timer::after(Duration::from_secs(5)).await;
                            Err("Could not connect to the desktop file chooser".into())
                        },
                    )
                    .await?;
                    choose(&connection, selection, &worker_cancel).await
                });
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { cancel, rx })
    }
    pub fn poll(&self) -> Option<Result<Option<PathBuf>, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("Desktop file chooser stopped".into())),
        }
    }
}
impl Drop for Picker {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
async fn cancelled(cancel: &AtomicBool) {
    while !cancel.load(Ordering::Acquire) {
        async_io::Timer::after(Duration::from_millis(50)).await;
    }
}
async fn close(request: &Proxy<'_>) {
    let _: Option<zbus::Result<()>> =
        future::race(async { Some(request.call("Close", &()).await) }, async {
            async_io::Timer::after(Duration::from_secs(2)).await;
            None
        })
        .await;
}
async fn choose(
    connection: &Connection,
    selection: Selection,
    cancel: &AtomicBool,
) -> Result<Option<PathBuf>, String> {
    let token = format!("razinux_{}", razinux_core::ProfileId::new_v4().simple());
    let sender = connection
        .unique_name()
        .ok_or("Desktop connection has no unique name")?
        .as_str()
        .trim_start_matches(':')
        .replace('.', "_");
    let expected = format!("{ROOT}/request/{sender}/{token}");
    let request = Proxy::new(
        connection,
        DESTINATION,
        expected.as_str(),
        "org.freedesktop.portal.Request",
    )
    .await
    .map_err(|e| e.to_string())?;
    // Install the subscription before OpenFile. A portal may respond before its
    // method reply reaches us; subscribing afterwards loses fast responses.
    let mut responses = request
        .receive_signal("Response")
        .await
        .map_err(|e| e.to_string())?;
    let chooser = Proxy::new(
        connection,
        DESTINATION,
        ROOT,
        "org.freedesktop.portal.FileChooser",
    )
    .await
    .map_err(|e| e.to_string())?;
    let mut options = HashMap::<&str, Value<'_>>::new();
    options.insert("handle_token", Value::from(token.as_str()));
    options.insert("multiple", Value::from(false));
    let filter = match &selection {
        Selection::Open => (
            "Profile files",
            vec![(0u32, "*.json"), (0u32, "*.synapse4")],
        ),
        Selection::OpenBlackSharkReference => (
            "BlackShark driver or headphone reference",
            vec![(0u32, "*.exe"), (0u32, "*.EXE"), (0u32, "*.json")],
        ),
        Selection::OpenLeviathanReference => (
            "Leviathan driver or speaker reference",
            vec![(0u32, "*.exe"), (0u32, "*.EXE"), (0u32, "*.json")],
        ),
        Selection::Save(_) => ("Razinux profiles", vec![(0u32, "*.json")]),
        Selection::SaveCapture(_) => ("Razinux captures", vec![(0u32, "*.json")]),
    };
    options.insert("filters", Value::from(vec![filter]));
    let (method, title) = match &selection {
        Selection::Open => ("OpenFile", "Import profile"),
        Selection::OpenLeviathanReference => ("OpenFile", "Import speaker reference"),
        Selection::OpenBlackSharkReference => ("OpenFile", "Import headphone reference"),
        Selection::SaveCapture(name) => {
            options.insert("current_name", Value::from(name.as_str()));
            ("SaveFile", "Export capture")
        }
        Selection::Save(name) => {
            options.insert("current_name", Value::from(name.as_str()));
            ("SaveFile", "Export profile")
        }
    };
    let handle: Result<OwnedObjectPath, String> = future::race(
        async {
            chooser
                .call(method, &("", title, options))
                .await
                .map_err(|e| e.to_string())
        },
        async {
            future::race(cancelled(cancel), async {
                async_io::Timer::after(Duration::from_secs(10)).await;
            })
            .await;
            Err("Desktop file chooser did not open or was cancelled".into())
        },
    )
    .await;
    let handle = match handle {
        Ok(h) => h,
        Err(e) => {
            close(&request).await;
            return if cancel.load(Ordering::Acquire) {
                Ok(None)
            } else {
                Err(e)
            };
        }
    };
    if handle.as_str() != expected {
        if let Ok(other) = Proxy::new(
            connection,
            DESTINATION,
            handle.as_str(),
            "org.freedesktop.portal.Request",
        )
        .await
        {
            close(&other).await;
        }
        return Err("Desktop file chooser returned an unsupported request handle".into());
    }
    let response = future::race(async { responses.next().await }, async {
        cancelled(cancel).await;
        None
    })
    .await;
    let Some(response) = response else {
        close(&request).await;
        return if cancel.load(Ordering::Acquire) {
            Ok(None)
        } else {
            Err("Desktop file chooser disconnected".into())
        };
    };
    let (status, mut results): (u32, HashMap<String, OwnedValue>) =
        response.body().deserialize().map_err(|e| e.to_string())?;
    match status {
        0 => {
            let uris: Vec<String> = results
                .remove("uris")
                .ok_or("Desktop file chooser returned no file")?
                .try_into()
                .map_err(|e: zbus::zvariant::Error| e.to_string())?;
            if uris.len() != 1 {
                return Err("Choose one file".into());
            }
            local_path(&uris[0]).map(Some)
        }
        1 => Ok(None),
        _ => Err("Desktop file chooser could not select a file".into()),
    }
}
fn local_path(uri: &str) -> Result<PathBuf, String> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let rest = uri.strip_prefix("file://").ok_or("Choose a local file")?;
    let path = rest
        .strip_prefix("localhost/")
        .map(|p| format!("/{p}"))
        .unwrap_or_else(|| rest.to_owned());
    if !path.starts_with('/') || path.contains(['?', '#']) {
        return Err("Choose a local file".into());
    }
    let bytes = percent_encoding::percent_decode_str(&path).collect::<Vec<_>>();
    if bytes.contains(&0) {
        return Err("Invalid file path".into());
    }
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        sync::atomic::AtomicUsize,
    };
    struct Bus(Child, String);
    impl Bus {
        fn start() -> Self {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut address = String::new();
            BufReader::new(child.stdout.take().unwrap())
                .read_line(&mut address)
                .unwrap();
            Self(child, address.trim().to_owned())
        }
    }
    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    struct Request(Arc<AtomicUsize>);
    #[zbus::interface(name = "org.freedesktop.portal.Request")]
    impl Request {
        async fn close(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    struct Chooser {
        status: u32,
        closed: Arc<AtomicUsize>,
        ready: Arc<AtomicBool>,
    }
    impl Chooser {
        async fn reply(
            &self,
            options: HashMap<String, OwnedValue>,
            connection: &Connection,
            header: &zbus::message::Header<'_>,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            let token: String = options
                .get("handle_token")
                .unwrap()
                .try_clone()
                .unwrap()
                .try_into()
                .unwrap();
            let sender = header
                .sender()
                .unwrap()
                .as_str()
                .trim_start_matches(':')
                .replace('.', "_");
            let path: OwnedObjectPath = format!("{ROOT}/request/{sender}/{token}")
                .try_into()
                .unwrap();
            connection
                .object_server()
                .at(path.clone(), Request(self.closed.clone()))
                .await
                .unwrap();
            self.ready.store(true, Ordering::Release);
            if self.status != 99 {
                let results = HashMap::from([(
                    "uris",
                    Value::from(vec!["file:///tmp/portal%20profile.json"]),
                )]);
                connection
                    .emit_signal(
                        None::<&str>,
                        path.as_str(),
                        "org.freedesktop.portal.Request",
                        "Response",
                        &(self.status, results),
                    )
                    .await
                    .unwrap();
            }
            Ok(path)
        }
    }
    #[zbus::interface(name = "org.freedesktop.portal.FileChooser")]
    impl Chooser {
        async fn open_file(
            &self,
            _parent: &str,
            _title: &str,
            options: HashMap<String, OwnedValue>,
            #[zbus(connection)] connection: &Connection,
            #[zbus(header)] header: zbus::message::Header<'_>,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            self.reply(options, connection, &header).await
        }
        async fn save_file(
            &self,
            _parent: &str,
            _title: &str,
            options: HashMap<String, OwnedValue>,
            #[zbus(connection)] connection: &Connection,
            #[zbus(header)] header: zbus::message::Header<'_>,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            assert_eq!(
                <&str>::try_from(options.get("current_name").unwrap()).unwrap(),
                if _title == "Export capture" {
                    "capture.json"
                } else {
                    "profile.json"
                }
            );
            self.reply(options, connection, &header).await
        }
    }
    async fn exercise(
        status: u32,
        selection: Selection,
        cancel: Arc<AtomicBool>,
    ) -> (Result<Option<PathBuf>, String>, usize) {
        exercise_with_readiness(
            status,
            selection,
            cancel,
            Arc::new(AtomicBool::new(false)),
            Duration::ZERO,
        )
        .await
    }
    async fn exercise_with_readiness(
        status: u32,
        selection: Selection,
        cancel: Arc<AtomicBool>,
        ready: Arc<AtomicBool>,
        setup_delay: Duration,
    ) -> (Result<Option<PathBuf>, String>, usize) {
        async_io::Timer::after(setup_delay).await;
        let bus = Bus::start();
        let closed = Arc::new(AtomicUsize::new(0));
        let _server = zbus::connection::Builder::address(bus.1.as_str())
            .unwrap()
            .name(DESTINATION)
            .unwrap()
            .serve_at(
                ROOT,
                Chooser {
                    status,
                    closed: closed.clone(),
                    ready,
                },
            )
            .unwrap()
            .build()
            .await
            .unwrap();
        let client = zbus::connection::Builder::address(bus.1.as_str())
            .unwrap()
            .build()
            .await
            .unwrap();
        let result = future::race(choose(&client, selection, &cancel), async {
            async_io::Timer::after(Duration::from_secs(3)).await;
            panic!("File chooser test timed out")
        })
        .await;
        (result, closed.load(Ordering::SeqCst))
    }
    #[test]
    fn actual_bus_handles_fast_response_save_options_and_user_cancellation() {
        future::block_on(async {
            for selection in [
                Selection::Open,
                Selection::OpenLeviathanReference,
                Selection::OpenBlackSharkReference,
                Selection::Save("profile.json".into()),
                Selection::SaveCapture("capture.json".into()),
            ] {
                let (result, _) = exercise(0, selection, Arc::new(AtomicBool::new(false))).await;
                assert_eq!(
                    result.unwrap(),
                    Some(PathBuf::from("/tmp/portal profile.json"))
                );
            }
            assert_eq!(
                exercise(1, Selection::Open, Arc::new(AtomicBool::new(false)))
                    .await
                    .0
                    .unwrap(),
                None
            );
            assert!(
                exercise(2, Selection::Open, Arc::new(AtomicBool::new(false)))
                    .await
                    .0
                    .is_err()
            );
        });
    }
    #[test]
    fn cancelling_an_outstanding_picker_closes_its_actual_portal_request() {
        future::block_on(async {
            let cancel = Arc::new(AtomicBool::new(false));
            let flag = cancel.clone();
            let ready = Arc::new(AtomicBool::new(false));
            // Deliberately exceed the old 150 ms cancellation delay. Cancellation
            // must target an outstanding request, even on a busy CI runner.
            let work = exercise_with_readiness(
                99,
                Selection::Open,
                cancel,
                ready.clone(),
                Duration::from_millis(300),
            );
            let trigger = async {
                while !ready.load(Ordering::Acquire) {
                    async_io::Timer::after(Duration::from_millis(1)).await;
                }
                flag.store(true, Ordering::Release);
                future::pending::<()>().await;
                unreachable!()
            };
            let (result, closed) = future::race(work, trigger).await;
            assert_eq!(result.unwrap(), None);
            assert_eq!(closed, 1);
        });
    }
    #[test]
    fn local_file_uris_decode_without_accepting_remote_or_other_schemes() {
        assert_eq!(
            local_path("file:///tmp/a%20b%23c.json").unwrap(),
            PathBuf::from("/tmp/a b#c.json")
        );
        assert_eq!(
            local_path("file://localhost/tmp/a.json").unwrap(),
            PathBuf::from("/tmp/a.json")
        );
        for uri in [
            "https://example.com/a",
            "file://remote/tmp/a",
            "file:///tmp/a?query",
            "file:///tmp/a#fragment",
            "file:///tmp/%00a",
        ] {
            assert!(local_path(uri).is_err(), "{uri}");
        }
    }
}
