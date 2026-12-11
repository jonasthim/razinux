//! The desktop tray wakes the window thread without running D-Bus in an egui frame.
use eframe::egui;
use ksni::{TrayMethods, menu::StandardItem};
use razinux_gui::workspace_connection::ServiceConfig;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use zbus::{Connection, fdo::DBusProxy, names::OwnedUniqueName, proxy::CacheProperties};

const PATH: &str = "/org/razinux/Tray";
const INTERFACE: &str = "org.razinux.Tray";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const PLASMA: &str = "org.kde.plasmashell";
const MONITOR_INTERVAL: Duration = Duration::from_millis(500);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const RETRY_DELAY: Duration = Duration::from_secs(2);

pub fn name(config: &ServiceConfig) -> String {
    let mut scoped = DefaultHasher::new();
    (&config.runtime, &config.state).hash(&mut scoped);
    format!("org.razinux.Tray.Session{:016x}", scoped.finish())
}

/// Reuse an opted-in desktop in the same workspace and bus. A missing tray
/// immediately falls through to the usual desktop entry point.
pub fn open_existing(name: &str) -> bool {
    futures_lite::future::block_on(futures_lite::future::or(
        async {
            let connection = Connection::session().await.ok()?;
            let proxy = zbus::Proxy::new(&connection, name, PATH, INTERFACE)
                .await
                .ok()?;
            proxy
                .call_with_flags("Open", zbus::proxy::MethodFlags::NoAutoStart.into(), &())
                .await
                .ok()
                .flatten()
        },
        async {
            async_io::Timer::after(Duration::from_millis(500)).await;
            None
        },
    ))
    .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Open,
    HostLost,
    Quit,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Status {
    #[default]
    Off,
    Starting,
    Ready,
    Unavailable,
}

#[derive(Default)]
struct Signals {
    state: Mutex<State>,
    wake: Condvar,
}

#[derive(Default)]
struct State {
    action: Option<Action>,
    context: Option<egui::Context>,
    status: Status,
}

impl State {
    fn enqueue(&mut self, action: Action) {
        self.action = self.action.max(Some(action));
    }
}

impl Signals {
    fn request(&self, action: Action) -> bool {
        self.update(|state| {
            if state.status == Status::Ready {
                state.enqueue(action);
                true
            } else {
                false
            }
        })
    }

    fn update<T>(&self, edit: impl FnOnce(&mut State) -> T) -> T {
        let (result, context) = {
            let mut state = self.state.lock().unwrap();
            (edit(&mut state), state.context.clone())
        };
        self.wake.notify_one();
        if let Some(context) = context {
            context.request_repaint();
        }
        result
    }
}

pub struct Tray {
    name: String,
    signals: Arc<Signals>,
    registration: Option<Registration>,
    enabled: bool,
}

struct Registration {
    stop: Arc<AtomicBool>,
    worker: JoinHandle<()>,
}

impl Tray {
    pub fn new(name: String) -> Self {
        Self {
            name,
            signals: Arc::default(),
            registration: None,
            enabled: false,
        }
    }

    pub fn set_context(&self, context: Option<egui::Context>) {
        self.signals.state.lock().unwrap().context = context;
    }

    pub fn sync(&mut self, enabled: bool) {
        if let Some(registration) = &self.registration
            && registration.worker.is_finished()
        {
            self.registration = None;
        }
        if self.enabled != enabled {
            self.enabled = enabled;
            if !enabled {
                if let Some(registration) = &self.registration {
                    registration.stop.store(true, Ordering::Release);
                }
                self.signals.update(|state| {
                    state.status = Status::Off;
                    state.action = None;
                });
                return;
            }
            self.signals.update(|state| state.status = Status::Starting);
        }
        let status = self.signals.state.lock().unwrap().status;
        if status != Status::Starting || self.registration.is_some() {
            return;
        }
        let name = self.name.clone();
        let signals = self.signals.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = stop.clone();
        match thread::Builder::new()
            .name("razinux-tray".into())
            .spawn(move || {
                let task = Session {
                    signals,
                    stop: worker_stop,
                };
                futures_lite::future::block_on(task.run(&name));
            }) {
            Ok(worker) => self.registration = Some(Registration { stop, worker }),
            Err(_) => self
                .signals
                .update(|state| state.status = Status::Unavailable),
        }
    }

    pub fn description(&self) -> &'static str {
        match self.signals.state.lock().unwrap().status {
            Status::Off => "Keep Razinux available in the tray after closing its window.",
            Status::Starting => "Connecting to the system tray…",
            Status::Ready => "Close the window to keep Razinux in the tray.",
            Status::Unavailable => {
                "The system tray is unavailable. Closing the window exits the app."
            }
        }
    }

    pub fn ready(&self) -> bool {
        self.signals.state.lock().unwrap().status == Status::Ready
    }

    pub fn starting(&self) -> bool {
        self.signals.state.lock().unwrap().status == Status::Starting
    }

    pub fn poll(&self) -> Option<Action> {
        self.signals.state.lock().unwrap().action.take()
    }

    pub fn wait(&self) -> Action {
        let state = self.signals.state.lock().unwrap();
        self.signals
            .wake
            .wait_while(state, |state| state.action.is_none())
            .unwrap()
            .action
            .take()
            .expect("a tray action woke the parked window")
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        if let Some(registration) = &self.registration {
            registration.stop.store(true, Ordering::Release);
        }
    }
}

struct Session {
    signals: Arc<Signals>,
    stop: Arc<AtomicBool>,
}

struct PlasmaHost {
    owner: OwnedUniqueName,
    name: String,
}

impl Session {
    async fn run(&self, name: &str) {
        let mut last_error = None;
        while !self.stop.load(Ordering::Acquire) {
            let registration = futures_lite::future::or(self.register(name), async {
                async_io::Timer::after(CONNECT_TIMEOUT).await;
                Err("registration timed out".into())
            })
            .await;
            match registration {
                Ok((connection, plasma, handle)) => {
                    last_error = None;
                    self.monitor(connection, plasma, handle).await;
                }
                Err(error) => {
                    self.lost();
                    if last_error.as_ref() != Some(&error) {
                        eprintln!("Razinux system tray: {error}");
                        last_error = Some(error);
                    }
                }
            }
            if !self.stop.load(Ordering::Acquire) {
                async_io::Timer::after(RETRY_DELAY).await;
            }
        }
    }

    async fn monitor(
        &self,
        connection: Connection,
        plasma: Option<PlasmaHost>,
        handle: ksni::Handle<Indicator>,
    ) {
        self.signals.update(|state| {
            if !self.stop.load(Ordering::Acquire) {
                state.status = Status::Ready;
            }
        });
        while !self.stop.load(Ordering::Acquire) {
            async_io::Timer::after(MONITOR_INTERVAL).await;
            if handle.is_closed() || !host_present(&connection, plasma.as_ref()).await {
                break;
            }
        }
        self.lost();
        futures_lite::future::or(handle.shutdown(), async {
            async_io::Timer::after(CONNECT_TIMEOUT).await;
        })
        .await;
    }

    async fn register(
        &self,
        name: &str,
    ) -> Result<(Connection, Option<PlasmaHost>, ksni::Handle<Indicator>), String> {
        let connection = zbus::connection::Builder::session()
            .and_then(|builder| builder.serve_at(PATH, OpenDesktop(self.signals.clone())))
            .and_then(|builder| builder.name(name))
            .map_err(|error| error.to_string())?
            .method_timeout(CONNECT_TIMEOUT)
            .build()
            .await
            .map_err(|error| error.to_string())?;
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let plasma = if desktop
            .split(':')
            .any(|name| name.eq_ignore_ascii_case("KDE"))
        {
            // The watcher property stays true without a Plasma panel.
            let owner = owner(&connection, PLASMA)
                .await
                .ok_or("the Plasma shell is unavailable")?;
            let pid = DBusProxy::new(&connection)
                .await
                .map_err(|error| error.to_string())?
                .get_connection_unix_process_id((&owner).into())
                .await
                .map_err(|error| error.to_string())?;
            let host = PlasmaHost {
                owner,
                name: format!("org.kde.StatusNotifierHost-{pid}"),
            };
            Some(host)
        } else {
            None
        };
        if !host_present(&connection, plasma.as_ref()).await {
            return Err("the notifier host is unavailable".into());
        }
        let handle = Indicator {
            signals: self.signals.clone(),
            pixmap: icon(),
        }
        .spawn()
        .await
        .map_err(|error| error.to_string())?;
        Ok((connection, plasma, handle))
    }

    fn lost(&self) {
        if !self.stop.load(Ordering::Acquire) {
            self.signals.update(|state| {
                if !self.stop.load(Ordering::Acquire) {
                    if state.status == Status::Ready {
                        state.enqueue(Action::HostLost);
                    }
                    state.status = Status::Unavailable;
                }
            });
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.lost();
    }
}

async fn owner(connection: &Connection, name: &str) -> Option<OwnedUniqueName> {
    let proxy = DBusProxy::new(connection).await.ok()?;
    proxy.get_name_owner(name.try_into().ok()?).await.ok()
}

async fn host_present(connection: &Connection, plasma: Option<&PlasmaHost>) -> bool {
    if let Some(host) = plasma
        && (owner(connection, PLASMA).await.as_ref() != Some(&host.owner)
            || owner(connection, &host.name).await.as_ref() != Some(&host.owner))
    {
        return false;
    }
    let Ok(builder) = zbus::proxy::Builder::<zbus::Proxy<'_>>::new(connection)
        .destination(WATCHER)
        .and_then(|builder| builder.path("/StatusNotifierWatcher"))
        .and_then(|builder| builder.interface(WATCHER))
    else {
        return false;
    };
    let Ok(proxy) = builder.cache_properties(CacheProperties::No).build().await else {
        return false;
    };
    proxy
        .get_property("IsStatusNotifierHostRegistered")
        .await
        .unwrap_or(false)
}

struct OpenDesktop(Arc<Signals>);

#[zbus::interface(name = "org.razinux.Tray")]
impl OpenDesktop {
    fn open(&self) -> bool {
        self.0.request(Action::Open)
    }
}

struct Indicator {
    signals: Arc<Signals>,
    pixmap: Vec<ksni::Icon>,
}

impl ksni::Tray for Indicator {
    fn id(&self) -> String {
        "razinux".into()
    }
    fn title(&self) -> String {
        "Razinux".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.pixmap.clone()
    }
    fn activate(&mut self, _: i32, _: i32) {
        self.signals.request(Action::Open);
    }
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        false
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Open Razinux".into(),
                activate: Box::new(|tray: &mut Self| {
                    tray.signals.request(Action::Open);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit Razinux".into(),
                activate: Box::new(|tray: &mut Self| {
                    tray.signals.request(Action::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn icon() -> Vec<ksni::Icon> {
    const LOGO: &[u8] = include_bytes!("../../../docs/design/assets/logo.svg");
    egui_extras::image::load_svg_bytes(LOGO, &Default::default())
        .into_iter()
        .map(|image| ksni::Icon {
            width: image.resolution()[0] as i32,
            height: image.resolution()[1] as i32,
            data: image
                .pixels()
                .iter()
                .flat_map(|pixel| {
                    let [r, g, b, a] = pixel.to_srgba_unmultiplied();
                    [a, r, g, b]
                })
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_quit_can_neither_be_replaced_by_a_reopen_nor_lost_with_the_host() {
        let tray = Tray::new("org.razinux.Tray.Test".into());
        assert!(!tray.signals.request(Action::Quit));
        tray.signals.update(|state| state.status = Status::Ready);
        assert!(tray.signals.request(Action::Open));
        assert!(tray.signals.request(Action::Quit));
        assert!(tray.signals.request(Action::Open));
        Session {
            signals: tray.signals.clone(),
            stop: Arc::default(),
        }
        .lost();
        assert!(!tray.ready());
        assert!(!tray.signals.request(Action::Open));
        assert!(matches!(tray.wait(), Action::Quit));
        assert!(tray.poll().is_none());
    }
}
