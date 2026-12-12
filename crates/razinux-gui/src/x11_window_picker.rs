//! An explicit X11 window selection with a private connection for the input grabs.
use crate::{
    foreground::wait,
    x11_foreground::{atom, bounded, window_class},
};
use std::{
    collections::{HashSet, VecDeque},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use x11rb_async::{
    connection::Connection,
    protocol::{
        Event,
        xproto::{
            AtomEnum, ButtonPressEvent, ConnectionExt, Cursor, EventMask, GrabMode, GrabStatus,
            Window,
        },
    },
    rust_connection::RustConnection,
};

const SELECTION_TIMEOUT: Duration = Duration::from_secs(30);
const CURRENT_TIME: u32 = 0;
const ESCAPE_KEYSYM: u32 = 0xff1b;
const CROSSHAIR_GLYPH: u16 = 34;
const MAX_MANAGED_WINDOWS: u32 = 8_192;
const MAX_FRAME_WINDOWS: usize = 128;

pub(crate) async fn select(cancel: &AtomicBool) -> Result<Option<String>, &'static str> {
    futures_lite::future::or(select_window(), async {
        wait(cancel, SELECTION_TIMEOUT).await;
        if cancel.load(Ordering::Acquire) {
            Ok(None)
        } else {
            Err("Window selection timed out.")
        }
    })
    .await
}

async fn select_window() -> Result<Option<String>, &'static str> {
    let (connection, screen, driver) = bounded(RustConnection::connect(None))
        .await
        .map_err(|_| "Could not connect to the X11 display.")?;
    let root = connection
        .setup()
        .roots
        .get(screen)
        .ok_or("Could not find the X11 screen.")?
        .root;

    futures_lite::future::or(
        async {
            let (cursor, escape) = bounded(async {
                Ok::<_, ()>((
                    crosshair(&connection).await?,
                    escape_keys(&connection).await?,
                ))
            })
            .await
            .map_err(|_| "Could not prepare X11 window selection.")?;
            bounded(grab(&connection, root, cursor))
                .await
                .map_err(|_| "Could not take control of the X11 pointer and keyboard.")?;
            let click = click_or_escape(&connection, root, &escape)
                .await
                .map_err(|_| "Lost the X11 window selection.")?;
            bounded(ungrab(&connection))
                .await
                .map_err(|_| "Lost the X11 window selection.")?;
            let Some(click) = click else { return Ok(None) };
            bounded(selected_class(&connection, root, click))
                .await
                .map_err(|_| "Could not read the selected X11 window.")
        },
        async {
            let _ = driver.await;
            Err("Lost the X11 display connection.")
        },
    )
    .await
}

async fn crosshair(connection: &RustConnection) -> Result<Cursor, ()> {
    let font = connection.generate_id().await.map_err(|_| ())?;
    let cursor = connection.generate_id().await.map_err(|_| ())?;
    connection
        .open_font(font, b"cursor")
        .await
        .map_err(|_| ())?
        .check()
        .await
        .map_err(|_| ())?;
    connection
        .create_glyph_cursor(
            cursor,
            font,
            font,
            CROSSHAIR_GLYPH,
            CROSSHAIR_GLYPH + 1,
            0,
            0,
            0,
            u16::MAX,
            u16::MAX,
            u16::MAX,
        )
        .await
        .map_err(|_| ())?
        .check()
        .await
        .map_err(|_| ())?;
    Ok(cursor)
}

async fn escape_keys(connection: &RustConnection) -> Result<Vec<u8>, ()> {
    let setup = connection.setup();
    let first = setup.min_keycode;
    let count = setup
        .max_keycode
        .checked_sub(first)
        .and_then(|range| range.checked_add(1))
        .ok_or(())?;
    let reply = connection
        .get_keyboard_mapping(first, count)
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?;
    let width = usize::from(reply.keysyms_per_keycode);
    if width == 0 || reply.keysyms.len() != width * usize::from(count) {
        return Err(());
    }
    let escape: Vec<u8> = (first..=setup.max_keycode)
        .zip(reply.keysyms.chunks_exact(width))
        .filter_map(|(keycode, symbols)| symbols.contains(&ESCAPE_KEYSYM).then_some(keycode))
        .collect();
    if escape.is_empty() {
        Err(())
    } else {
        Ok(escape)
    }
}

async fn grab(connection: &RustConnection, root: Window, cursor: Cursor) -> Result<(), ()> {
    let reply = connection
        .grab_keyboard(false, root, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?;
    if reply.status != GrabStatus::SUCCESS {
        return Err(());
    }
    let reply = connection
        .grab_pointer(
            false,
            root,
            EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
            0_u32,
            cursor,
            CURRENT_TIME,
        )
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?;
    if reply.status == GrabStatus::SUCCESS {
        Ok(())
    } else {
        Err(())
    }
}

async fn ungrab(connection: &RustConnection) -> Result<(), ()> {
    connection
        .ungrab_pointer(CURRENT_TIME)
        .await
        .map_err(|_| ())?
        .check()
        .await
        .map_err(|_| ())?;
    connection
        .ungrab_keyboard(CURRENT_TIME)
        .await
        .map_err(|_| ())?
        .check()
        .await
        .map_err(|_| ())
}

async fn click_or_escape(
    connection: &RustConnection,
    root: Window,
    escape: &[u8],
) -> Result<Option<ButtonPressEvent>, ()> {
    let mut press = None;
    loop {
        match connection.wait_for_event().await.map_err(|_| ())? {
            Event::ButtonPress(event)
                if event.detail == 1 && event.root == root && event.same_screen =>
            {
                press = Some(event);
            }
            Event::ButtonRelease(event) if event.detail == 1 => {
                if let Some(press) = press.take()
                    && event.root == root
                    && event.same_screen
                    && event.child == press.child
                {
                    return Ok(Some(press));
                }
            }
            Event::KeyRelease(event) if escape.contains(&event.detail) => return Ok(None),
            _ => {}
        }
    }
}

async fn selected_class(
    connection: &RustConnection,
    root: Window,
    click: ButtonPressEvent,
) -> Result<Option<String>, ()> {
    if click.child == 0 {
        return Ok(None);
    }
    let list = atom(connection, b"_NET_CLIENT_LIST").await?;
    let reply = connection
        .get_property(false, root, list, AtomEnum::WINDOW, 0, MAX_MANAGED_WINDOWS)
        .await
        .map_err(|_| ())?
        .reply()
        .await
        .map_err(|_| ())?;
    if reply.type_ != u32::from(AtomEnum::WINDOW) || reply.bytes_after != 0 {
        return Err(());
    }
    let clients: HashSet<_> = reply.value32().ok_or(())?.collect();

    // Follow the click into client content. Decorations may be siblings of the client.
    let mut under_pointer = click.child;
    for _ in 0..MAX_FRAME_WINDOWS {
        if clients.contains(&under_pointer) {
            return window_class(connection, under_pointer)
                .await
                .map_err(|_| ());
        }
        let reply = connection
            .translate_coordinates(root, under_pointer, click.root_x, click.root_y)
            .await
            .map_err(|_| ())?
            .reply()
            .await
            .map_err(|_| ())?;
        if !reply.same_screen || reply.child == 0 {
            break;
        }
        under_pointer = reply.child;
    }

    // Only use a decoration's enclosing frame if it owns one unambiguous managed client.
    let mut pending = VecDeque::from([click.child]);
    let mut candidate = None;
    let mut seen = 0;
    while let Some(window) = pending.pop_front() {
        seen += 1;
        if clients.contains(&window) {
            if candidate.replace(window).is_some() {
                return Ok(None);
            }
        } else {
            let reply = connection
                .query_tree(window)
                .await
                .map_err(|_| ())?
                .reply()
                .await
                .map_err(|_| ())?;
            if seen + pending.len() + reply.children.len() > MAX_FRAME_WINDOWS {
                return Ok(None);
            }
            pending.extend(reply.children);
        }
    }
    if let Some(window) = candidate {
        window_class(connection, window).await.map_err(|_| ())
    } else {
        Ok(None)
    }
}
