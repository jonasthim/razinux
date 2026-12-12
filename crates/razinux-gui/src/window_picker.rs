//! One explicit native window selection.
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    time::Duration,
};
use zbus::{Connection, Proxy, proxy::MethodFlags, zvariant::OwnedValue};

pub(crate) type Selection = Result<Option<String>, String>;
const UNAVAILABLE: &str =
    "Window selection requires KWin. Choose New rule to enter a window class manually.";

pub(crate) struct WindowPicker {
    reply: Receiver<Selection>,
    x11_cancel: Option<Arc<AtomicBool>>,
    pub draft_epoch: Option<u64>,
    pub close_warned: bool,
}

impl WindowPicker {
    pub fn start(epoch: u64) -> Result<Self, String> {
        let (send, reply) = mpsc::channel();
        let x11_cancel =
            crate::foreground::desktop_is_x11().then(|| Arc::new(AtomicBool::new(false)));
        let worker_cancel = x11_cancel.clone();
        std::thread::Builder::new()
            .name("razinux-window-picker".into())
            .spawn(move || {
                let result = futures_lite::future::block_on(async {
                    if let Some(cancel) = worker_cancel {
                        match crate::x11_window_picker::select(&cancel).await {
                            Ok(Some(class)) => {
                                literal_class(Some(&class)).map(|class| Some(class.to_owned()))
                            }
                            Ok(None) => Ok(None),
                            Err(error) => Err(error.into()),
                        }
                    } else {
                        select_kwin_window().await
                    }
                });
                let _ = send.send(result);
            })
            .map_err(|error| error.to_string())?;
        let mut picker = Self::pending(epoch, reply);
        picker.x11_cancel = x11_cancel;
        Ok(picker)
    }

    pub(super) fn pending(epoch: u64, reply: Receiver<Selection>) -> Self {
        Self {
            reply,
            x11_cancel: None,
            draft_epoch: Some(epoch),
            close_warned: false,
        }
    }

    pub fn cancel_x11(&self) -> bool {
        if let Some(cancel) = &self.x11_cancel {
            cancel.store(true, Ordering::Release);
            return true;
        }
        false
    }

    pub fn poll(&self) -> Option<Selection> {
        match self.reply.try_recv() {
            Ok(reply) => Some(reply),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) if self.x11_cancel.is_some() => {
                Some(Err("Window selection stopped.".into()))
            }
            Err(TryRecvError::Disconnected) => Some(Err(
                "Window selection stopped. Press Escape if KWin is still waiting for a click."
                    .into(),
            )),
        }
    }
}

impl Drop for WindowPicker {
    fn drop(&mut self) {
        self.cancel_x11();
    }
}

async fn select_kwin_window() -> Selection {
    let bus = futures_lite::future::race(
        async {
            Connection::session()
                .await
                .map_err(|_| UNAVAILABLE.to_owned())
        },
        async {
            async_io::Timer::after(Duration::from_secs(5)).await;
            Err(UNAVAILABLE.to_owned())
        },
    )
    .await?;
    let kwin = Proxy::new(&bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?;
    let properties: HashMap<String, OwnedValue> = match kwin
        .call_with_flags("queryWindowInfo", MethodFlags::NoAutoStart.into(), &())
        .await
    {
        Ok(Some(reply)) => reply,
        Err(zbus::Error::MethodError(name, _, _))
            if name.as_str() == "org.kde.KWin.Error.UserCancel" =>
        {
            return Ok(None);
        }
        Err(zbus::Error::MethodError(name, _, _))
            if matches!(
                name.as_str(),
                "org.freedesktop.DBus.Error.ServiceUnknown"
                    | "org.freedesktop.DBus.Error.NameHasNoOwner"
                    | "org.freedesktop.DBus.Error.UnknownMethod"
                    | "org.freedesktop.DBus.Error.UnknownObject"
            ) =>
        {
            return Err(UNAVAILABLE.into());
        }
        Err(error) => {
            return Err(format!(
                "Could not finish window selection ({error}). Press Escape if KWin is still waiting for a click."
            ));
        }
        Ok(None) => return Err("KWin returned no window selection.".into()),
    };
    let class = properties
        .get("resourceClass")
        .and_then(|v| <&str>::try_from(v).ok());
    literal_class(class).map(|class| Some(class.to_owned()))
}

fn literal_class(class: Option<&str>) -> Result<&str, String> {
    let Some(class) = class.filter(|value| {
        !value.trim().is_empty()
            && value.chars().count() <= 256
            && !value.chars().any(char::is_control)
    }) else {
        return Err(
            "This window has no usable window class. Choose New rule to enter one manually.".into(),
        );
    };
    if class.contains(['*', '?']) {
        return Err("The selected class contains a wildcard. Choose New rule to enter the intended pattern.".into());
    }
    Ok(class)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_literal_class_that_fits_a_rule_is_accepted() {
        let max = "界".repeat(256);
        assert_eq!(literal_class(Some(&max)).unwrap(), max);
        for class in [
            None,
            Some(" "),
            Some("line\nbreak"),
            Some("steam_app_*"),
            Some("app?"),
            Some(&"界".repeat(257)),
        ] {
            assert!(literal_class(class).is_err());
        }
    }
}
