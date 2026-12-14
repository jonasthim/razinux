//! X11 text paste with bounded clipboard snapshot and restoration.
use std::os::fd::{AsFd, BorrowedFd};
use std::{
    io, thread,
    time::{Duration, Instant},
};

use x11rb::{
    COPY_DEPTH_FROM_PARENT, CURRENT_TIME, NONE,
    connection::Connection as _,
    cookie::{Cookie, VoidCookie},
    errors::ConnectionError,
    protocol::{
        Event, res,
        xfixes::{self, SelectionEventMask},
        xproto::{
            Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, CreateWindowAux,
            EventMask, GetPropertyReply, InputFocus, PropMode, Property, SelectionNotifyEvent,
            SelectionRequestEvent, Timestamp, Window, WindowClass,
        },
        xtest,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
    x11_utils::TryParse,
};

const MAX_TARGETS: usize = 16;
const MAX_TARGET_BYTES: u32 = 65_536;
const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
const EVENT_POLL: Duration = Duration::from_millis(2);
const KEY_CONTROL_L: u32 = 0xffe3;
const KEY_V: u32 = u32::from_be_bytes([0, 0, 0, b'v']);

/// Whether this client still owns the original data after a paste transaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClipboardAfterPaste {
    Restored,
    ReplacedByAnotherClient,
}

struct SelectionAtoms {
    clipboard: Atom,
    targets: Atom,
    timestamp: Atom,
    utf8: Atom,
    incr: Atom,
    clock: Atom,
    transfer: Atom,
}

impl SelectionAtoms {
    fn load(connection: &RustConnection) -> io::Result<Self> {
        let intern =
            |name| -> io::Result<Atom> { Ok(reply(connection.intern_atom(false, name))?.atom) };
        Ok(Self {
            clipboard: intern(b"CLIPBOARD")?,
            targets: intern(b"TARGETS")?,
            timestamp: intern(b"TIMESTAMP")?,
            utf8: intern(b"UTF8_STRING")?,
            incr: intern(b"INCR")?,
            clock: intern(b"RAZINUX_CLIPBOARD_CLOCK")?,
            transfer: intern(b"RAZINUX_CLIPBOARD_SNAPSHOT")?,
        })
    }
}

#[derive(Clone)]
struct SelectionData {
    target: Atom,
    type_: Atom,
    format: u8,
    items: u32,
    bytes: Vec<u8>,
}

struct Snapshot {
    owner: Window,
    changes: u64,
    data: Vec<SelectionData>,
}

struct PreparedPaste {
    focus: Window,
    client: res::Client,
    keys: [u8; 2],
    snapshot: Snapshot,
    data: Vec<SelectionData>,
}

struct OfferedSelection {
    since: Timestamp,
    data: Vec<SelectionData>,
}

struct EditorTransfer {
    client: res::Client,
    reply: Option<(Window, Atom)>,
    read: bool,
}

/// A long-lived owner of the X11 selection. Continue dispatching after
/// restoration so applications can read the original clipboard content.
pub struct X11TextClipboard {
    connection: RustConnection,
    window: Window,
    atoms: SelectionAtoms,
    changes: u64,
    offered: Option<OfferedSelection>,
    editor: Option<EditorTransfer>,
    prepared: Option<PreparedPaste>,
}

impl X11TextClipboard {
    pub fn connect(display: &str) -> io::Result<Self> {
        if !crate::xorg_playback::local_display(display) {
            return Err(io::Error::other("Text paste requires a local X11 display"));
        }
        let (connection, screen) = x11(x11rb::connect(Some(display)))?;
        let fixes = reply(xfixes::query_version(&connection, 2, 0))?;
        let resources = reply(res::query_version(&connection, 1, 0))?;
        let test = reply(xtest::get_version(&connection, 2, 2))?;
        if fixes.major_version < 2 || resources.server_major < 1 || test.major_version < 2 {
            return Err(io::Error::other(
                "The X11 clipboard extensions are unavailable",
            ));
        }
        let atoms = SelectionAtoms::load(&connection)?;
        let root = connection.setup().roots[screen].root;
        let window = x11(connection.generate_id())?;
        checked(connection.create_window(
            COPY_DEPTH_FROM_PARENT,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        ))?;
        let selection_events = SelectionEventMask::SET_SELECTION_OWNER
            | SelectionEventMask::SELECTION_WINDOW_DESTROY
            | SelectionEventMask::SELECTION_CLIENT_CLOSE;
        checked(xfixes::select_selection_input(
            &connection,
            window,
            atoms.clipboard,
            selection_events,
        ))?;
        Ok(Self {
            connection,
            window,
            atoms,
            changes: 0,
            offered: None,
            editor: None,
            prepared: None,
        })
    }

    /// Paste into the client that owns the current input focus.
    ///
    /// Completion observes the editor client's deletion of the converted UTF-8
    /// property. The receiver's application-level insertion is its own action.
    pub fn paste(&mut self, text: &str) -> io::Result<ClipboardAfterPaste> {
        self.prepare_paste(text)?;
        self.commit_paste()
    }

    /// Take a snapshot before the caller authorises the paste.
    pub fn prepare_paste(&mut self, text: &str) -> io::Result<()> {
        self.prepared = None;
        if text.is_empty() || text.contains('\0') || text.len() > MAX_TARGET_BYTES as usize {
            return Err(io::Error::other(
                "Text paste requires nonempty UTF-8 text within the lab limit",
            ));
        }
        let focus = self.focus()?;
        let client = reply(res::query_clients(&self.connection))?
            .clients
            .into_iter()
            .find(|client| belongs_to(client, focus))
            .ok_or_else(|| io::Error::other("The focused X11 client could not be identified"))?;
        let keys = self.paste_keys()?;
        let snapshot = self.snapshot()?;
        let data = vec![SelectionData {
            target: self.atoms.utf8,
            type_: self.atoms.utf8,
            format: 8,
            items: text.len() as u32,
            bytes: text.as_bytes().to_vec(),
        }];

        self.prepared = Some(PreparedPaste {
            focus,
            client,
            keys,
            snapshot,
            data,
        });
        Ok(())
    }

    pub fn discard_prepared_paste(&mut self) {
        self.prepared = None;
    }

    /// Recheck the prepared owner and focused window before emitting a chord.
    pub fn commit_paste(&mut self) -> io::Result<ClipboardAfterPaste> {
        let PreparedPaste {
            focus,
            client,
            keys,
            snapshot,
            data,
        } = self
            .prepared
            .take()
            .ok_or_else(|| io::Error::other("No prepared X11 paste"))?;
        let since = self.server_time(Instant::now() + EVENT_TIMEOUT)?;
        let send = self.with_server_grab(|clipboard| {
            clipboard.dispatch_pending()?;
            if clipboard.changes != snapshot.changes || clipboard.owner()? != snapshot.owner {
                return Err(io::Error::other(
                    "The clipboard changed while preparing the paste",
                ));
            }
            if clipboard.focus()? != focus {
                return Err(io::Error::other(
                    "The target lost focus while preparing the paste",
                ));
            }
            clipboard.require_idle_keyboard()?;
            clipboard.install(since, data)?;
            clipboard.editor = Some(EditorTransfer {
                client,
                reply: None,
                read: false,
            });
            clipboard.send_paste(keys)
        });
        if self.editor.is_none() {
            return send.map(|()| ClipboardAfterPaste::Restored);
        }

        let delivery = send.and_then(|()| self.wait_for_editor());
        let restore = self.restore(snapshot, since);
        if let Some((window, _)) = self.editor.take().and_then(|editor| editor.reply) {
            // The requestor can destroy its temporary window immediately after reading.
            let _ = self
                .connection
                .change_window_attributes(
                    window,
                    &ChangeWindowAttributesAux::new().event_mask(EventMask::NO_EVENT),
                )
                .and_then(|request| {
                    request.ignore_error();
                    self.connection.flush()
                });
        }
        match (delivery, restore) {
            (_, Err(error)) | (Err(error), Ok(_)) => Err(error),
            (Ok(()), Ok(result)) => Ok(result),
        }
    }

    /// Serve the restored clipboard until another owner replaces it.
    pub fn serve_until_replaced(&mut self) -> io::Result<()> {
        self.dispatch_pending()?;
        while self.offered.is_some() {
            let event = x11(self.connection.wait_for_event())?;
            self.handle_event(event)?;
        }
        Ok(())
    }

    /// Handle available events without blocking on the next clipboard request.
    pub fn dispatch_pending(&mut self) -> io::Result<bool> {
        while let Some(event) = x11(self.connection.poll_for_event())? {
            self.handle_event(event)?;
        }
        Ok(self.offered.is_some())
    }

    pub fn event_descriptor(&self) -> BorrowedFd<'_> {
        self.connection.stream().as_fd()
    }

    fn focus(&self) -> io::Result<Window> {
        let focus = reply(self.connection.get_input_focus())?.focus;
        if focus == NONE || focus == u32::from(InputFocus::POINTER_ROOT) {
            return Err(io::Error::other("No focused X11 editor"));
        }
        Ok(focus)
    }

    fn owner(&self) -> io::Result<Window> {
        Ok(reply(self.connection.get_selection_owner(self.atoms.clipboard))?.owner)
    }

    fn with_server_grab<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> io::Result<T>,
    ) -> io::Result<T> {
        checked(self.connection.grab_server())?;
        let result = operation(self);
        checked(self.connection.ungrab_server())?;
        result
    }

    fn install(&mut self, since: Timestamp, data: Vec<SelectionData>) -> io::Result<()> {
        checked(
            self.connection
                .set_selection_owner(self.window, self.atoms.clipboard, since),
        )?;
        if self.owner()? != self.window {
            return Err(io::Error::other(
                "The X11 server refused clipboard ownership",
            ));
        }
        self.offered = Some(OfferedSelection { since, data });
        Ok(())
    }

    fn restore(&mut self, snapshot: Snapshot, since: Timestamp) -> io::Result<ClipboardAfterPaste> {
        self.with_server_grab(move |clipboard| {
            if clipboard.owner()? != clipboard.window {
                clipboard.offered = None;
                return Ok(ClipboardAfterPaste::ReplacedByAnotherClient);
            }
            // Keep the temporary owner's timestamp so a newer X11 request
            // queued behind the grab can still take ownership.
            if snapshot.owner == NONE {
                checked(clipboard.connection.set_selection_owner(
                    NONE,
                    clipboard.atoms.clipboard,
                    since,
                ))?;
                clipboard.offered = None;
            } else {
                clipboard.install(since, snapshot.data)?;
            }
            Ok(ClipboardAfterPaste::Restored)
        })
    }

    fn snapshot(&mut self) -> io::Result<Snapshot> {
        self.dispatch_pending()?;
        let owner = self.owner()?;
        let changes = self.changes;
        let data = if owner == self.window {
            self.offered
                .as_ref()
                .map(|selection| selection.data.clone())
                .ok_or_else(|| io::Error::other("The owned clipboard snapshot was lost"))?
        } else if owner == NONE {
            Vec::new()
        } else {
            self.capture_external()?
        };
        Ok(Snapshot {
            owner,
            changes,
            data,
        })
    }

    fn capture_external(&mut self) -> io::Result<Vec<SelectionData>> {
        let deadline = Instant::now() + EVENT_TIMEOUT;
        let targets = self.convert(self.atoms.targets, deadline)?;
        if targets.value_len as usize > MAX_TARGETS + 4 {
            return Err(io::Error::other(
                "The clipboard target list exceeds the lab limit",
            ));
        }
        let list = targets
            .value32()
            .filter(|_| targets.type_ == u32::from(AtomEnum::ATOM))
            .ok_or_else(|| io::Error::other("The clipboard did not provide a target list"))?;
        let mut data = Vec::new();
        for target in list {
            if target == self.atoms.targets || target == self.atoms.timestamp {
                continue;
            }
            let name = reply(self.connection.get_atom_name(target))?.name;
            if matches!(name.as_slice(), b"MULTIPLE" | b"SAVE_TARGETS") {
                continue;
            }
            if !data_target(&name) || data.len() == MAX_TARGETS {
                return Err(io::Error::other(
                    "The clipboard advertises unsupported targets",
                ));
            }
            if data
                .iter()
                .any(|entry: &SelectionData| entry.target == target)
            {
                continue;
            }
            let reply = self.convert(target, deadline)?;
            data.push(SelectionData {
                target,
                type_: reply.type_,
                format: reply.format,
                items: reply.value_len,
                bytes: reply.value,
            });
        }
        if data.is_empty() {
            return Err(io::Error::other(
                "The clipboard has no supported content to preserve",
            ));
        }
        Ok(data)
    }

    fn convert(&mut self, target: Atom, deadline: Instant) -> io::Result<GetPropertyReply> {
        let time = self.server_time(deadline)?;
        checked(self.connection.convert_selection(
            self.window,
            self.atoms.clipboard,
            target,
            self.atoms.transfer,
            time,
        ))?;
        let window = self.window;
        let clipboard = self.atoms.clipboard;
        let property = self.wait_for(deadline, |event| match event {
            Event::SelectionNotify(event)
                if event.requestor == window
                    && event.selection == clipboard
                    && event.target == target
                    && event.time == time =>
            {
                Some(event.property)
            }
            _ => None,
        })?;
        if property != self.atoms.transfer {
            return Err(io::Error::other("The clipboard owner refused a target"));
        }
        let reply = reply(self.connection.get_property(
            false,
            self.window,
            property,
            AtomEnum::ANY,
            0,
            MAX_TARGET_BYTES / 4,
        ))?;
        if reply.bytes_after != 0
            || reply.type_ == self.atoms.incr
            || !matches!(reply.format, 8 | 16 | 32)
        {
            return Err(io::Error::other(
                "The clipboard target cannot be preserved by this lab",
            ));
        }
        checked(self.connection.delete_property(self.window, property))?;
        Ok(reply)
    }

    fn server_time(&mut self, deadline: Instant) -> io::Result<Timestamp> {
        checked(self.connection.change_property8(
            PropMode::REPLACE,
            self.window,
            self.atoms.clock,
            AtomEnum::INTEGER,
            &[0],
        ))?;
        let window = self.window;
        let clock = self.atoms.clock;
        self.wait_for(deadline, |event| match event {
            Event::PropertyNotify(event) if event.window == window && event.atom == clock => {
                Some(event.time)
            }
            _ => None,
        })
    }

    fn wait_for<T>(
        &mut self,
        deadline: Instant,
        mut value: impl FnMut(&Event) -> Option<T>,
    ) -> io::Result<T> {
        while Instant::now() < deadline {
            if let Some(event) = x11(self.connection.poll_for_event())? {
                if let Some(value) = value(&event) {
                    return Ok(value);
                }
                self.handle_event(event)?;
            } else {
                thread::sleep(EVENT_POLL);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "The X11 clipboard did not respond",
        ))
    }

    fn handle_event(&mut self, event: Event) -> io::Result<()> {
        match event {
            Event::XfixesSelectionNotify(event)
                if event.response_type & 0x80 == 0 && event.selection == self.atoms.clipboard =>
            {
                self.changes = self.changes.wrapping_add(1);
            }
            Event::SelectionClear(event)
                if event.response_type & 0x80 == 0
                    && event.selection == self.atoms.clipboard
                    && event.owner == self.window
                    && self.owner()? != self.window =>
            {
                self.offered = None;
            }
            Event::SelectionRequest(request)
                if request.response_type & 0x80 == 0
                    && request.selection == self.atoms.clipboard =>
            {
                self.serve(request)?;
            }
            Event::PropertyNotify(event)
                if event.response_type & 0x80 == 0
                    && event.state == Property::DELETE
                    && let Some(editor) = &mut self.editor
                    && editor.reply == Some((event.window, event.atom)) =>
            {
                editor.read = true;
            }
            _ => {}
        }
        Ok(())
    }

    fn serve(&mut self, request: SelectionRequestEvent) -> io::Result<()> {
        let property = if request.property == NONE {
            request.target
        } else {
            request.property
        };
        let mut reply = SelectionNotifyEvent {
            response_type: x11rb::protocol::xproto::SELECTION_NOTIFY_EVENT,
            sequence: 0,
            requestor: request.requestor,
            selection: request.selection,
            time: request.time,
            target: request.target,
            property: NONE,
        };
        if let Some(selection) = &self.offered {
            let connection = &self.connection;
            let stored = selection
                .data
                .iter()
                .find(|entry| entry.target == request.target);
            if request.target == self.atoms.targets {
                let targets: Vec<_> = [self.atoms.targets, self.atoms.timestamp]
                    .into_iter()
                    .chain(selection.data.iter().map(|entry| entry.target))
                    .collect();
                x11(connection.change_property32(
                    PropMode::REPLACE,
                    request.requestor,
                    property,
                    AtomEnum::ATOM,
                    &targets,
                ))?
                .ignore_error();
                reply.property = property;
            } else if request.target == self.atoms.timestamp {
                x11(connection.change_property32(
                    PropMode::REPLACE,
                    request.requestor,
                    property,
                    AtomEnum::INTEGER,
                    &[selection.since],
                ))?
                .ignore_error();
                reply.property = property;
            } else if let Some(entry) = stored {
                if entry.target == self.atoms.utf8
                    && let Some(editor) = &mut self.editor
                    && editor.reply.is_none()
                    && belongs_to(&editor.client, request.requestor)
                {
                    let watch = x11(connection.change_window_attributes(
                        request.requestor,
                        &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
                    ))?;
                    if watch.check().is_ok() {
                        editor.reply = Some((request.requestor, property));
                    }
                }
                x11(connection.change_property(
                    PropMode::REPLACE,
                    request.requestor,
                    property,
                    entry.type_,
                    entry.format,
                    entry.items,
                    &entry.bytes,
                ))?
                .ignore_error();
                reply.property = property;
            }
        }
        x11(self
            .connection
            .send_event(false, request.requestor, EventMask::NO_EVENT, reply))?
        .ignore_error();
        x11(self.connection.flush())
    }

    fn wait_for_editor(&mut self) -> io::Result<()> {
        let deadline = Instant::now() + EVENT_TIMEOUT;
        while Instant::now() < deadline {
            let owns = self.dispatch_pending()?;
            if self.editor.as_ref().is_some_and(|editor| editor.read) {
                return Ok(());
            }
            if !owns {
                return Err(io::Error::other(
                    "The clipboard changed before the editor read it",
                ));
            }
            thread::sleep(EVENT_POLL);
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "The editor did not consume the temporary clipboard",
        ))
    }

    fn paste_keys(&self) -> io::Result<[u8; 2]> {
        let setup = self.connection.setup();
        let min = setup.min_keycode;
        let count = setup.max_keycode - min + 1;
        let map = reply(self.connection.get_keyboard_mapping(min, count))?;
        let width = usize::from(map.keysyms_per_keycode);
        let modifiers = reply(self.connection.get_modifier_mapping())?;
        let keys_per_modifier = usize::from(modifiers.keycodes_per_modifier());
        let control = &modifiers.keycodes[keys_per_modifier * 2..keys_per_modifier * 3];
        let key = |symbol, candidates: Option<&[u8]>| {
            map.keysyms
                .chunks_exact(width.max(1))
                .zip(min..=setup.max_keycode)
                .find(|(row, key)| {
                    row[0] == symbol && candidates.is_none_or(|modifiers| modifiers.contains(key))
                })
                .map(|(_, key)| key)
        };
        match (key(KEY_CONTROL_L, Some(control)), key(KEY_V, None)) {
            (Some(control), Some(v)) => Ok([control, v]),
            _ => Err(io::Error::other(
                "The X11 keymap cannot supply the lab paste shortcut",
            )),
        }
    }

    fn require_idle_keyboard(&self) -> io::Result<()> {
        if reply(self.connection.query_keymap())?
            .keys
            .iter()
            .any(|byte| *byte != 0)
        {
            return Err(io::Error::other("Release held keys before the X11 paste"));
        }
        Ok(())
    }

    fn send_paste(&self, [control, v]: [u8; 2]) -> io::Result<()> {
        use x11rb::protocol::xproto::{KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
        let events = [
            (KEY_PRESS_EVENT, control),
            (KEY_PRESS_EVENT, v),
            (KEY_RELEASE_EVENT, v),
            (KEY_RELEASE_EVENT, control),
        ];
        let requests = events.map(|(edge, key)| {
            xtest::fake_input(&self.connection, edge, key, CURRENT_TIME, NONE, 0, 0, 0)
        });
        for request in requests {
            checked(request)?;
        }
        Ok(())
    }
}

fn data_target(name: &[u8]) -> bool {
    matches!(
        name,
        b"UTF8_STRING" | b"STRING" | b"TEXT" | b"COMPOUND_TEXT"
    ) || name.starts_with(b"text/")
        || name.starts_with(b"image/")
        || name.starts_with(b"application/")
}

fn belongs_to(client: &res::Client, window: Window) -> bool {
    window & !client.resource_mask == client.resource_base
}

fn x11<T>(result: Result<T, impl std::fmt::Display>) -> io::Result<T> {
    result.map_err(|error| io::Error::other(format!("X11 clipboard: {error}")))
}

fn reply<T: TryParse>(
    request: Result<Cookie<'_, RustConnection, T>, ConnectionError>,
) -> io::Result<T> {
    x11(x11(request)?.reply())
}

fn checked(request: Result<VoidCookie<'_, RustConnection>, ConnectionError>) -> io::Result<()> {
    x11(x11(request)?.check())
}
