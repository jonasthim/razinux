//! Short-lived RemoteDesktop consent owned by the playback worker.
use futures_lite::{StreamExt, future};
use razinux_core::ProfileId;
use std::{
    collections::HashMap,
    future::Future,
    io,
    os::unix::net::UnixStream,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use zbus::{
    Connection, Proxy,
    proxy::SignalStream,
    zvariant::{OwnedFd, OwnedObjectPath, OwnedValue, Value},
};

const DESTINATION: &str = "org.freedesktop.portal.Desktop";
const OBJECT: &str = "/org/freedesktop/portal/desktop";
const REMOTE: &str = "org.freedesktop.portal.RemoteDesktop";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";
const CALL_TIMEOUT: Duration = Duration::from_secs(5);
const CLOSE_TIMEOUT: Duration = Duration::from_millis(750);
const CONSENT_TIMEOUT: Duration = Duration::from_secs(60);

type Options<'a> = HashMap<&'a str, Value<'a>>;
type Response = (u32, HashMap<String, OwnedValue>);

pub(super) fn stopped() -> io::Error {
    io::Error::new(
        io::ErrorKind::Interrupted,
        "Wayland macro playback cancelled",
    )
}

pub(super) async fn bounded<T>(
    work: impl Future<Output = io::Result<T>>,
    cancel: &AtomicBool,
    timeout: Duration,
) -> io::Result<T> {
    if cancel.load(Ordering::Acquire) {
        return Err(stopped());
    }
    future::race(
        work,
        future::race(
            async {
                while !cancel.load(Ordering::Acquire) {
                    async_io::Timer::after(Duration::from_millis(20)).await;
                }
                Err(stopped())
            },
            async {
                async_io::Timer::after(timeout).await;
                Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Wayland playback request expired",
                ))
            },
        ),
    )
    .await
}

#[derive(Clone, Copy)]
enum Operation<'a> {
    Create(&'a str),
    Select(&'a OwnedObjectPath, u32),
    Start(&'a OwnedObjectPath),
}

impl Operation<'_> {
    async fn call(self, remote: &Proxy<'_>, token: &str) -> zbus::Result<OwnedObjectPath> {
        let mut options = Options::from([("handle_token", Value::from(token))]);
        match self {
            Self::Create(session_token) => {
                options.insert("session_handle_token", Value::from(session_token));
                remote.call("CreateSession", &(options,)).await
            }
            Self::Select(session, devices) => {
                options.insert("types", Value::from(devices));
                options.insert("persist_mode", Value::from(0u32));
                remote.call("SelectDevices", &(session, options)).await
            }
            Self::Start(session) => remote.call("Start", &(session, "", options)).await,
        }
    }
}

struct RemoteDesktop {
    bus: Connection,
    sender: String,
}

impl RemoteDesktop {
    async fn connect(cancel: &AtomicBool) -> io::Result<Self> {
        let bus = bounded(
            async { Connection::session().await.map_err(io::Error::other) },
            cancel,
            CALL_TIMEOUT,
        )
        .await?;
        let sender = bus
            .unique_name()
            .ok_or_else(|| io::Error::other("Missing session-bus identity"))?
            .as_str()
            .trim_start_matches(':')
            .replace('.', "_");
        Ok(Self { bus, sender })
    }

    async fn request(
        &self,
        remote: &Proxy<'_>,
        operation: Operation<'_>,
        cancel: &AtomicBool,
    ) -> io::Result<Response> {
        let token = format!("razinux_{}", ProfileId::new_v4().simple());
        let path = format!("{OBJECT}/request/{}/{token}", self.sender);
        let proxy = bounded(
            async {
                Proxy::new(&self.bus, DESTINATION, path.as_str(), REQUEST)
                    .await
                    .map_err(io::Error::other)
            },
            cancel,
            CALL_TIMEOUT,
        )
        .await?;
        let mut responses = bounded(
            async {
                proxy
                    .receive_signal("Response")
                    .await
                    .map_err(io::Error::other)
            },
            cancel,
            CALL_TIMEOUT,
        )
        .await?;
        let result = async {
            let actual = bounded(
                async {
                    operation
                        .call(remote, &token)
                        .await
                        .map_err(io::Error::other)
                },
                cancel,
                CALL_TIMEOUT,
            )
            .await?;
            if actual.as_str() != path {
                return Err(io::Error::other(
                    "RemoteDesktop returned an unexpected request path",
                ));
            }
            bounded(
                async {
                    responses
                        .next()
                        .await
                        .ok_or_else(|| io::Error::other("RemoteDesktop ended the request"))?
                        .body()
                        .deserialize()
                        .map_err(io::Error::other)
                },
                cancel,
                if matches!(operation, Operation::Start(_)) {
                    CONSENT_TIMEOUT
                } else {
                    CALL_TIMEOUT
                },
            )
            .await
        }
        .await;
        if result.is_err() {
            let _ = close(&proxy).await;
        }
        result
    }
}

async fn close(proxy: &Proxy<'_>) -> io::Result<()> {
    bounded(
        async { proxy.call("Close", &()).await.map_err(io::Error::other) },
        &AtomicBool::new(false),
        CLOSE_TIMEOUT,
    )
    .await
}

fn granted((status, values): Response) -> io::Result<HashMap<String, OwnedValue>> {
    match status {
        0 => Ok(values),
        1 => Err(stopped()),
        _ => Err(io::Error::other(
            "RemoteDesktop declined the playback request",
        )),
    }
}

pub(super) async fn with_session<T>(
    devices: u32,
    cancel: &AtomicBool,
    play: impl AsyncFnOnce(UnixStream, &mut SignalStream<'_>) -> io::Result<T>,
) -> io::Result<T> {
    let owner = RemoteDesktop::connect(cancel).await?;
    let remote = bounded(
        async {
            Proxy::new(&owner.bus, DESTINATION, OBJECT, REMOTE)
                .await
                .map_err(io::Error::other)
        },
        cancel,
        CALL_TIMEOUT,
    )
    .await?;
    bounded(
        async {
            let version: u32 = remote
                .get_property("version")
                .await
                .map_err(io::Error::other)?;
            let available: u32 = remote
                .get_property("AvailableDeviceTypes")
                .await
                .map_err(io::Error::other)?;
            if version < 2 || devices & available != devices {
                return Err(io::Error::other(
                    "RemoteDesktop does not offer the required Wayland input devices",
                ));
            }
            Ok(())
        },
        cancel,
        CALL_TIMEOUT,
    )
    .await?;
    let token = format!("razinux_{}", ProfileId::new_v4().simple());
    let expected = format!("{OBJECT}/session/{}/{token}", owner.sender);
    let session = OwnedObjectPath::try_from(expected.as_str()).map_err(io::Error::other)?;
    let session_proxy = bounded(
        async {
            Proxy::new(&owner.bus, DESTINATION, session.as_str(), SESSION)
                .await
                .map_err(io::Error::other)
        },
        cancel,
        CALL_TIMEOUT,
    )
    .await?;
    let mut closed = bounded(
        async {
            session_proxy
                .receive_signal("Closed")
                .await
                .map_err(io::Error::other)
        },
        cancel,
        CALL_TIMEOUT,
    )
    .await?;
    let outcome = async {
        let mut result = granted(
            owner
                .request(&remote, Operation::Create(&token), cancel)
                .await?,
        )?;
        let path = result
            .remove("session_handle")
            .and_then(|value| String::try_from(value).ok());
        if path.as_deref() != Some(expected.as_str()) {
            return Err(io::Error::other(
                "RemoteDesktop returned an unexpected session path",
            ));
        }
        granted(
            owner
                .request(&remote, Operation::Select(&session, devices), cancel)
                .await?,
        )?;
        let mut selected = granted(
            owner
                .request(&remote, Operation::Start(&session), cancel)
                .await?,
        )?;
        if selected
            .remove("devices")
            .and_then(|value| u32::try_from(value).ok())
            != Some(devices)
        {
            return Err(io::Error::other(
                "RemoteDesktop returned different input permissions",
            ));
        }
        let fd: OwnedFd = bounded(
            async {
                remote
                    .call("ConnectToEIS", &(&session, Options::new()))
                    .await
                    .map_err(io::Error::other)
            },
            cancel,
            CALL_TIMEOUT,
        )
        .await?;
        play(
            UnixStream::from(std::os::fd::OwnedFd::from(fd)),
            &mut closed,
        )
        .await
    }
    .await;
    let cleanup = close(&session_proxy).await;
    outcome.and_then(|outcome| cleanup.map(|()| outcome))
}
