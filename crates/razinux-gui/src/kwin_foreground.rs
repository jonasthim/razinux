//! An ordinary-user foreground class observer for the KDE window picker contract.
use std::{
    fs::{self, DirBuilder},
    future::Future,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use zbus::{Connection, Proxy, fdo, message::Header, names::OwnedUniqueName, proxy::MethodFlags};

const KWIN: &str = "org.kde.KWin";
const SCRIPTING: &str = "org.kde.kwin.Scripting";
const RECEIVER: &str = "/org/razinux/Foreground";
const CALL_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    pub sequence: u32,
    /// None means KWin reported no usable active window class.
    pub window_class: Option<String>,
}

#[derive(Clone)]
struct Receiver {
    owner: OwnedUniqueName,
    latest: Arc<Mutex<Option<Foreground>>>,
}

#[zbus::interface(name = "org.razinux.Foreground1")]
impl Receiver {
    fn observe(&self, sample: &str, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        if header.sender().map(|name| name.as_str()) != Some(self.owner.as_str()) {
            return Err(fdo::Error::AccessDenied("Expected the KWin owner".into()));
        }
        let next = parse_sample(sample)?;
        let mut latest = self
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if latest
            .as_ref()
            .is_none_or(|old| next.sequence > old.sequence)
        {
            *latest = Some(next);
        }
        Ok(())
    }
}

fn parse_sample(sample: &str) -> fdo::Result<Foreground> {
    let invalid = || fdo::Error::InvalidArgs("Invalid foreground observation".into());
    let (sequence, class) = sample.split_once('\n').ok_or_else(invalid)?;
    let sequence: u32 = sequence.parse().map_err(|_| invalid())?;
    if sequence == 0 {
        return Err(invalid());
    }
    let usable = !class.trim().is_empty()
        && class.chars().count() <= 512
        && !class.chars().any(char::is_control);
    Ok(Foreground {
        sequence,
        window_class: usable.then(|| class.to_owned()),
    })
}

struct ScriptFile {
    name: String,
    directory: PathBuf,
}

impl ScriptFile {
    fn write(destination: &OwnedUniqueName) -> Result<Self, String> {
        let name = format!("razinux-foreground-{}", razinux_core::ProfileId::new_v4());
        let directory = std::env::temp_dir().join(&name);
        DirBuilder::new()
            .mode(0o700)
            .create(&directory)
            .map_err(|error| error.to_string())?;
        let file = Self { name, directory };
        fs::write(
            file.path(),
            include_str!("kwin_foreground.js")
                .replace("RAZINUX_OBSERVER_ADDRESS", destination.as_str())
                .replace("RAZINUX_OBSERVER_SCRIPT", &file.name),
        )
        .map_err(|error| error.to_string())?;
        Ok(file)
    }

    fn path(&self) -> PathBuf {
        self.directory.join("observe.js")
    }
}

impl Drop for ScriptFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.path());
        let _ = fs::remove_dir(&self.directory);
    }
}

/// A temporary KWin script and its private reply object. The receiver accepts
/// only the compositor instance that loaded the script. Call `stop` on teardown.
#[must_use = "Stop the foreground observer to unload its KWin script"]
pub struct KwinForeground {
    bus: Connection,
    receiver: Receiver,
    script_name: String,
}

impl KwinForeground {
    pub async fn start() -> Result<Self, String> {
        let bus = bounded(Connection::session()).await?;
        let destination = bus
            .unique_name()
            .ok_or("Foreground observation requires a session bus")?;
        let receiver = Receiver {
            owner: owner(&bus).await?,
            latest: Arc::new(Mutex::new(None)),
        };
        let script = ScriptFile::write(destination)?;
        bounded(bus.object_server().at(RECEIVER, receiver.clone())).await?;
        let monitor = Self {
            bus,
            receiver,
            script_name: script.name.clone(),
        };
        let path = script.path();
        let path = path
            .to_str()
            .ok_or("KWin script path cannot be represented")?;
        if let Err(error) = monitor.load(path).await {
            let _ = monitor.stop().await;
            return Err(error);
        }
        Ok(monitor)
    }

    /// Check the current compositor name before returning observations. None
    /// means the initial observation has not arrived yet.
    pub async fn snapshot(&self) -> Result<Option<Foreground>, String> {
        if owner(&self.bus).await? != self.receiver.owner {
            return Err("The KWin foreground provider was replaced".into());
        }
        Ok(self
            .receiver
            .latest
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone())
    }

    pub async fn stop(self) -> Result<(), String> {
        let proxy = self.scripting().await?;
        let removed: Option<bool> = bounded(proxy.call_with_flags(
            "unloadScript",
            MethodFlags::NoAutoStart.into(),
            &(&self.script_name,),
        ))
        .await?;
        if removed != Some(true) {
            return Err("KWin did not confirm unloading the foreground script".into());
        }
        Ok(())
    }

    async fn scripting(&self) -> Result<Proxy<'_>, String> {
        bounded(Proxy::new(
            &self.bus,
            self.receiver.owner.clone(),
            "/Scripting",
            SCRIPTING,
        ))
        .await
    }

    async fn load(&self, path: &str) -> Result<(), String> {
        let proxy = self.scripting().await?;
        let id: Option<i32> = bounded(proxy.call_with_flags(
            "loadScript",
            MethodFlags::NoAutoStart.into(),
            &(path, &self.script_name),
        ))
        .await?;
        let id = id
            .filter(|id| *id >= 0)
            .ok_or("KWin declined the foreground script")?;
        let path = format!("/Scripting/Script{id}");
        let target = bounded(Proxy::new(
            &self.bus,
            self.receiver.owner.clone(),
            path.as_str(),
            "org.kde.kwin.Script",
        ))
        .await?;
        let _: Option<()> =
            bounded(target.call_with_flags("run", MethodFlags::NoAutoStart.into(), &())).await?;
        Ok(())
    }
}

async fn owner(bus: &Connection) -> Result<OwnedUniqueName, String> {
    let dbus = bounded(Proxy::new(
        bus,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ))
    .await?;
    bounded(dbus.call("GetNameOwner", &(KWIN,))).await
}

async fn bounded<T, E: std::fmt::Display>(
    call: impl Future<Output = Result<T, E>>,
) -> Result<T, String> {
    futures_lite::future::race(
        async { call.await.map_err(|error| error.to_string()) },
        async {
            async_io::Timer::after(CALL_TIMEOUT).await;
            Err("KWin foreground request timed out".into())
        },
    )
    .await
}

pub(crate) mod control;
#[cfg(test)]
mod tests;
