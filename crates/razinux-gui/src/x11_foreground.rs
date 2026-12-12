//! Read the application class of a window selected by an EWMH window manager.
use crate::foreground::{MAX_CLASS_LENGTH, SAMPLE_INTERVAL, wait};
use std::{
    future::Future,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use x11rb_async::{
    connection::Connection,
    errors::ReplyError,
    protocol::{
        ErrorKind,
        xproto::{Atom, AtomEnum, ConnectionExt, GetPropertyReply, Window},
    },
    rust_connection::RustConnection,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);
const CLASS_PROPERTY_WORDS: u32 = ((MAX_CLASS_LENGTH * 2 + 2).div_ceil(4)) as u32;

pub(crate) enum Reading {
    Changed,
    Active(Option<String>),
}

pub(crate) async fn observe(stop: &AtomicBool, mut publish: impl FnMut(Reading)) -> Result<(), ()> {
    let (connection, screen, driver) = bounded(RustConnection::connect(None)).await?;
    let root = connection.setup().roots.get(screen).ok_or(())?.root;
    futures_lite::future::or(
        async {
            let source = bounded(Observer::start(&connection, root)).await?;
            while !stop.load(Ordering::Acquire) {
                publish(bounded(source.read()).await?);
                wait(stop, SAMPLE_INTERVAL).await;
            }
            Ok(())
        },
        async {
            let _ = driver.await;
            Err(())
        },
    )
    .await
}

pub(crate) async fn bounded<T, E>(request: impl Future<Output = Result<T, E>>) -> Result<T, ()> {
    futures_lite::future::or(async { request.await.map_err(|_| ()) }, async {
        async_io::Timer::after(REQUEST_TIMEOUT).await;
        Err(())
    })
    .await
}

struct Observer<'a> {
    connection: &'a RustConnection,
    root: Window,
    owner: Window,
    manager_check: Atom,
    active_window: Atom,
}

impl<'a> Observer<'a> {
    async fn start(connection: &'a RustConnection, root: Window) -> Result<Self, ()> {
        let manager_check = atom(connection, b"_NET_SUPPORTING_WM_CHECK").await?;
        let active_window = atom(connection, b"_NET_ACTIVE_WINDOW").await?;
        let owner = window_property(connection, root, manager_check).await?;
        if owner == 0 || window_property(connection, owner, manager_check).await? != owner {
            return Err(());
        }
        Ok(Self {
            connection,
            root,
            owner,
            manager_check,
            active_window,
        })
    }

    async fn read(&self) -> Result<Reading, ()> {
        let before = self.active().await?;
        let property = if before == 0 {
            None
        } else {
            Some(window_class(self.connection, before).await)
        };
        // A window can disappear or lose focus while its class is being read.
        if self.active().await? != before {
            return Ok(Reading::Changed);
        }
        if window_property(self.connection, self.root, self.manager_check).await? != self.owner
            || window_property(self.connection, self.owner, self.manager_check).await? != self.owner
        {
            return Err(());
        }
        match property {
            None => Ok(Reading::Active(None)),
            Some(Ok(class)) => Ok(Reading::Active(class)),
            Some(Err(ReplyError::X11Error(error))) if error.error_kind == ErrorKind::Window => {
                Ok(Reading::Changed)
            }
            Some(Err(_)) => Err(()),
        }
    }

    async fn active(&self) -> Result<Window, ()> {
        window_property(self.connection, self.root, self.active_window).await
    }
}

pub(crate) async fn atom(connection: &RustConnection, name: &[u8]) -> Result<Atom, ()> {
    let atom = connection
        .intern_atom(true, name)
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?
        .atom;
    if atom == 0 { Err(()) } else { Ok(atom) }
}

async fn window_property(
    connection: &RustConnection,
    window: Window,
    atom: Atom,
) -> Result<Window, ()> {
    let reply = connection
        .get_property(false, window, atom, AtomEnum::WINDOW, 0, 1)
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?;
    if reply.type_ != u32::from(AtomEnum::WINDOW) || reply.value_len != 1 || reply.bytes_after != 0
    {
        return Err(());
    }
    reply
        .value32()
        .and_then(|mut values| values.next())
        .ok_or(())
}

pub(crate) async fn window_class(
    connection: &RustConnection,
    window: Window,
) -> Result<Option<String>, ReplyError> {
    let reply = connection
        .get_property(
            false,
            window,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            0,
            CLASS_PROPERTY_WORDS,
        )
        .await?
        .reply()
        .await?;
    Ok(class(&reply))
}

fn class(reply: &GetPropertyReply) -> Option<String> {
    if reply.type_ != u32::from(AtomEnum::STRING) || reply.format != 8 || reply.bytes_after != 0 {
        return None;
    }
    let mut strings = reply.value.strip_suffix(&[0])?.split(|byte| *byte == 0);
    strings.next()?;
    let application = strings.next()?;
    if strings.next().is_some() {
        return None;
    }
    // ICCCM STRING is Latin-1. Retain the application's exact class.
    let application: String = application.iter().copied().map(char::from).collect();
    crate::foreground::usable_class(&application).then_some(application)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn property(value: &[u8]) -> GetPropertyReply {
        GetPropertyReply {
            format: 8,
            type_: AtomEnum::STRING.into(),
            value_len: value.len() as u32,
            value: value.to_vec(),
            ..Default::default()
        }
    }

    #[test]
    fn matches_the_exact_latin1_application_class() {
        let reply = property(b"instance\0RazinuxFocusR\xe9named\0");
        assert_eq!(class(&reply).as_deref(), Some("RazinuxFocusRénamed"));
    }

    #[test]
    fn incomplete_or_ambiguous_properties_have_no_class() {
        for value in [
            b"instance\0missing terminator".as_slice(),
            b"instance\0class\0extra\0",
            b"instance\0\0",
        ] {
            assert_eq!(class(&property(value)), None);
        }
        let truncated = GetPropertyReply {
            bytes_after: 1,
            ..property(b"instance\0class\0")
        };
        assert_eq!(class(&truncated), None);
    }
}
