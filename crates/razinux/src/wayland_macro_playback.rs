//! Play saved Linux reports through an explicitly granted Wayland session.
use crate::linux_macro_playback::{LinuxMacroPlan, MacroSink};
use frame::{Action, Frame, KEYBOARD, POINTER};
use futures_lite::{StreamExt, future};
use razinux_core::{
    macro_runtime::{PlaybackState, Player},
    workspace::Macro,
};
use razinux_platform::input_output::OutputEvent;
use razinux_service::session::PlaybackOutcome;
use reis::{
    async_io::EiConvertEventStream,
    ei::{self, button::ButtonState, handshake::ContextType, keyboard::KeyState},
    event::{Connection, Device, DeviceCapability, EiEvent},
};
use std::{
    io,
    os::unix::net::UnixStream,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use zbus::proxy::SignalStream;

mod frame;
mod portal;

const ADMISSION: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(2);

pub struct WaylandPlan {
    player: Player,
    scope: u32,
}

impl WaylandPlan {
    pub fn prepare(program: Macro) -> io::Result<Self> {
        let mut scope = 0;
        let plan = LinuxMacroPlan::prepare_with(program, |events| {
            scope |= Frame::from_linux(events)?.scope;
            Ok(())
        })?;
        Ok(Self {
            player: plan.into_player(),
            scope,
        })
    }

    pub fn play(self, cancel: &AtomicBool) -> io::Result<PlaybackOutcome> {
        let result = future::block_on(portal::with_session(
            self.scope,
            cancel,
            async |socket, closed| self.play_granted(socket, closed, cancel).await,
        ));
        match result {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                Ok(PlaybackOutcome::Cancelled)
            }
            result => result,
        }
    }

    async fn play_granted(
        mut self,
        socket: UnixStream,
        closed: &mut SignalStream<'_>,
        cancel: &AtomicBool,
    ) -> io::Result<PlaybackOutcome> {
        let (mut output, mut events) = portal::bounded(
            future::race(EiOutput::admit(socket, self.scope), async {
                closed.next().await;
                Err(disconnected())
            }),
            cancel,
            ADMISSION,
        )
        .await?;
        let result = drive(&mut self.player, &mut output, &mut events, closed, cancel).await;
        // Explicitly release owned keys and buttons before ending emulation.
        let released = self
            .player
            .cancel(&mut MacroSink(|batch: &[OutputEvent]| output.emit(batch)))
            .map_err(io::Error::other);
        let finished = output.finish();
        result.and_then(|outcome| released.and(finished).map(|()| outcome))
    }
}

async fn drive(
    player: &mut Player,
    output: &mut EiOutput,
    events: &mut EiConvertEventStream,
    closed: &mut SignalStream<'_>,
    cancel: &AtomicBool,
) -> io::Result<PlaybackOutcome> {
    let start = Instant::now();
    player
        .trigger(
            true,
            0,
            &mut MacroSink(|batch: &[OutputEvent]| output.emit(batch)),
        )
        .map_err(io::Error::other)?;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Ok(PlaybackOutcome::Cancelled);
        }
        if future::poll_once(closed.next()).await.is_some() {
            return Err(disconnected());
        }
        for _ in 0..64 {
            let Some(event) = future::poll_once(events.next()).await else {
                break;
            };
            output.observe(event.ok_or_else(disconnected)?.map_err(io::Error::other)?)?;
        }
        let now = start.elapsed().as_micros().try_into().unwrap_or(u64::MAX);
        match player
            .poll(
                now,
                &mut MacroSink(|batch: &[OutputEvent]| output.emit(batch)),
            )
            .map_err(io::Error::other)?
        {
            PlaybackState::Running => {
                async_io::Timer::after(TICK).await;
            }
            PlaybackState::Finished => return Ok(PlaybackOutcome::Completed),
            _ => {
                return Err(io::Error::other(
                    "Unexpected Wayland playback scheduler state",
                ));
            }
        }
    }
}

struct EiOutput {
    connection: Connection,
    keyboard: Option<Device>,
    pointer: Option<Device>,
    scroll_axes: [bool; 2],
}

impl EiOutput {
    async fn admit(socket: UnixStream, scope: u32) -> io::Result<(Self, EiConvertEventStream)> {
        let context = ei::Context::new(socket)?;
        let (connection, mut events) = context
            .handshake_async_io("Razinux", ContextType::Sender)
            .await
            .map_err(io::Error::other)?;
        let mut output = Self {
            connection,
            keyboard: None,
            pointer: None,
            scroll_axes: [false; 2],
        };
        let mut wanted = reis::enumflags2::BitFlags::empty();
        if scope & KEYBOARD != 0 {
            wanted |= DeviceCapability::Keyboard;
        }
        if scope & POINTER != 0 {
            wanted |=
                DeviceCapability::Pointer | DeviceCapability::Button | DeviceCapability::Scroll;
        }
        while (scope & KEYBOARD != 0 && output.keyboard.is_none())
            || (scope & POINTER != 0 && output.pointer.is_none())
        {
            match events
                .next()
                .await
                .ok_or_else(disconnected)?
                .map_err(io::Error::other)?
            {
                EiEvent::SeatAdded(event) => {
                    event.seat.bind_capabilities(wanted);
                    output.connection.flush()?;
                }
                EiEvent::DeviceAdded(event) if event.device.device().version() >= 3 => {
                    event.device.device().ready();
                    output.connection.flush()?;
                }
                EiEvent::DeviceResumed(event) => {
                    let device = event.device;
                    if scope & KEYBOARD != 0
                        && output.keyboard.is_none()
                        && device.has_capability(DeviceCapability::Keyboard)
                    {
                        output.keyboard = Some(device.clone());
                    }
                    if scope & POINTER != 0
                        && output.pointer.is_none()
                        && [
                            DeviceCapability::Pointer,
                            DeviceCapability::Button,
                            DeviceCapability::Scroll,
                        ]
                        .into_iter()
                        .all(|capability| device.has_capability(capability))
                    {
                        output.pointer = Some(device);
                    }
                }
                EiEvent::DeviceRemoved(event) => {
                    output.remove(&event.device);
                }
                EiEvent::DevicePaused(event) => {
                    output.remove(&event.device);
                }
                EiEvent::Disconnected(_) => return Err(disconnected()),
                _ => {}
            }
        }
        for (index, device) in output.devices().enumerate() {
            device
                .device()
                .start_emulating(output.connection.serial(), index as u32 + 1);
        }
        output.connection.flush()?;
        Ok((output, events))
    }

    fn devices(&self) -> impl Iterator<Item = &Device> {
        self.keyboard.iter().chain(
            self.pointer
                .iter()
                .filter(|pointer| self.keyboard.as_ref() != Some(*pointer)),
        )
    }

    fn remove(&mut self, device: &Device) -> bool {
        let keyboard = self.keyboard.as_ref() == Some(device);
        let pointer = self.pointer.as_ref() == Some(device);
        if keyboard {
            self.keyboard.take();
        }
        if pointer {
            self.pointer.take();
        }
        keyboard || pointer
    }

    fn observe(&mut self, event: EiEvent) -> io::Result<()> {
        let removed = match event {
            EiEvent::DevicePaused(event) => self.remove(&event.device),
            EiEvent::DeviceRemoved(event) => self.remove(&event.device),
            EiEvent::Disconnected(_) => {
                self.keyboard.take();
                self.pointer.take();
                return Err(disconnected());
            }
            _ => false,
        };
        if removed { Err(disconnected()) } else { Ok(()) }
    }

    fn emit(&mut self, batch: &[OutputEvent]) -> io::Result<()> {
        let frame = Frame::from_linux(batch)?;
        if (frame.scope & KEYBOARD != 0 && self.keyboard.is_none())
            || (frame.scope & POINTER != 0 && self.pointer.is_none())
        {
            return Err(disconnected());
        }
        let mut keyboard_output = false;
        let mut pointer_output = false;
        for action in frame.actions {
            match action {
                Action::Edge(edge) if edge.button => {
                    let buttons: ei::Button = interface(&self.pointer)?;
                    buttons.button(
                        edge.code,
                        if edge.down {
                            ButtonState::Press
                        } else {
                            ButtonState::Released
                        },
                    );
                    pointer_output = true;
                }
                Action::Edge(edge) => {
                    let keyboard: ei::Keyboard = interface(&self.keyboard)?;
                    keyboard.key(
                        edge.code,
                        if edge.down {
                            KeyState::Press
                        } else {
                            KeyState::Released
                        },
                    );
                    keyboard_output = true;
                }
                Action::Motion if frame.motion != [0, 0] => {
                    let pointer: ei::Pointer = interface(&self.pointer)?;
                    pointer.motion_relative(frame.motion[0] as f32, frame.motion[1] as f32);
                    pointer_output = true;
                }
                Action::Scroll if frame.scroll != [0, 0] => {
                    let scroll: ei::Scroll = interface(&self.pointer)?;
                    scroll.scroll_discrete(frame.scroll[0], frame.scroll[1]);
                    self.scroll_axes[0] |= frame.scroll[0] != 0;
                    self.scroll_axes[1] |= frame.scroll[1] != 0;
                    pointer_output = true;
                }
                Action::Motion | Action::Scroll => {}
            }
        }
        let now = now_us();
        if keyboard_output {
            self.keyboard
                .as_ref()
                .ok_or_else(disconnected)?
                .device()
                .frame(self.connection.serial(), now);
        }
        if pointer_output && (!keyboard_output || self.pointer != self.keyboard) {
            self.pointer
                .as_ref()
                .ok_or_else(disconnected)?
                .device()
                .frame(self.connection.serial(), now);
        }
        self.connection.flush().map_err(io::Error::from)
    }

    fn finish(&mut self) -> io::Result<()> {
        if self.scroll_axes != [false, false]
            && let Some(pointer) = &self.pointer
        {
            let scroll = pointer.interface::<ei::Scroll>().ok_or_else(disconnected)?;
            scroll.scroll_stop(
                u32::from(self.scroll_axes[0]),
                u32::from(self.scroll_axes[1]),
                0,
            );
            pointer.device().frame(self.connection.serial(), now_us());
        }
        for device in self.devices() {
            device.device().stop_emulating(self.connection.serial());
        }
        self.connection.flush().map_err(io::Error::from)
    }
}

fn now_us() -> u64 {
    let time = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    time.tv_sec as u64 * 1_000_000 + time.tv_nsec as u64 / 1000
}

fn interface<T: ei::Interface>(device: &Option<Device>) -> io::Result<T> {
    device
        .as_ref()
        .and_then(Device::interface)
        .ok_or_else(disconnected)
}

fn disconnected() -> io::Error {
    io::Error::new(
        io::ErrorKind::BrokenPipe,
        "Wayland ended the macro playback input session",
    )
}
