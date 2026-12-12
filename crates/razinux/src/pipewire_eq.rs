//! Owns the client core that verifies and then installs the filter chain.
//! Keep the library optional for CLI commands that don't use PipeWire.
use libloading::Library;
use std::{
    cell::Cell,
    ffi::{CStr, c_char, c_int, c_void},
    io,
    ptr::{self, NonNull},
    time::{Duration, Instant},
};

type Handle = *mut c_void;

unsafe extern "C" {
    fn _exit(status: c_int) -> !;
}

struct Api {
    _library: Library,
    init: unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char),
    deinit: unsafe extern "C" fn(),
    new_loop: unsafe extern "C" fn(*const c_char, *const c_void) -> Handle,
    get_loop: unsafe extern "C" fn(Handle) -> Handle,
    start: unsafe extern "C" fn(Handle) -> c_int,
    stop: unsafe extern "C" fn(Handle),
    destroy_loop: unsafe extern "C" fn(Handle),
    lock: unsafe extern "C" fn(Handle),
    unlock: unsafe extern "C" fn(Handle),
    wait: unsafe extern "C" fn(Handle),
    timed_wait: unsafe extern "C" fn(Handle, c_int) -> c_int,
    signal: unsafe extern "C" fn(Handle, bool),
    new_context: unsafe extern "C" fn(Handle, Handle, usize) -> Handle,
    destroy_context: unsafe extern "C" fn(Handle),
    connect: unsafe extern "C" fn(Handle, Handle, usize) -> Handle,
    listen: unsafe extern "C" fn(Handle, *mut Hook, *const CoreEvents, Handle),
    set_object: unsafe extern "C" fn(Handle, *const c_char, Handle) -> c_int,
    load_module: unsafe extern "C" fn(Handle, *const c_char, *const c_char, Handle) -> Handle,
    listen_module: unsafe extern "C" fn(Handle, *mut Hook, *const ModuleEvents, Handle),
}

impl Api {
    fn open() -> io::Result<Self> {
        // SAFETY: Use the system PipeWire SONAME and the public ABI. Only this
        // worker loads it. The library stays loaded until its objects are gone.
        unsafe {
            let library = Library::new("libpipewire-0.3.so.0").map_err(io::Error::other)?;
            macro_rules! function {
                ($name:literal) => {
                    *library
                        .get(concat!($name, "\0").as_bytes())
                        .map_err(io::Error::other)?
                };
            }
            Ok(Self {
                init: function!("pw_init"),
                deinit: function!("pw_deinit"),
                new_loop: function!("pw_thread_loop_new"),
                get_loop: function!("pw_thread_loop_get_loop"),
                start: function!("pw_thread_loop_start"),
                stop: function!("pw_thread_loop_stop"),
                destroy_loop: function!("pw_thread_loop_destroy"),
                lock: function!("pw_thread_loop_lock"),
                unlock: function!("pw_thread_loop_unlock"),
                wait: function!("pw_thread_loop_wait"),
                timed_wait: function!("pw_thread_loop_timed_wait"),
                signal: function!("pw_thread_loop_signal"),
                new_context: function!("pw_context_new"),
                destroy_context: function!("pw_context_destroy"),
                connect: function!("pw_context_connect"),
                listen: function!("pw_proxy_add_object_listener"),
                set_object: function!("pw_context_set_object"),
                load_module: function!("pw_context_load_module"),
                listen_module: function!("pw_impl_module_add_listener"),
                _library: library,
            })
        }
    }
}

// Public spa_hook and pw_core_events layouts. The unused callback slots are null.
#[derive(Default)]
#[repr(C)]
struct Hook {
    next: Handle,
    prev: Handle,
    callbacks: *const c_void,
    data: Handle,
    removed: Option<unsafe extern "C" fn(*mut Hook)>,
    private: Handle,
}

#[repr(C)]
struct CoreEvents {
    version: u32,
    info: Option<unsafe extern "C" fn(Handle, *const CoreInfo)>,
    done: Option<unsafe extern "C" fn()>,
    ping: Option<unsafe extern "C" fn()>,
    error: Option<unsafe extern "C" fn(Handle, u32, c_int, c_int, *const c_char)>,
    remove_id: Option<unsafe extern "C" fn()>,
    bound_id: Option<unsafe extern "C" fn()>,
    add_mem: Option<unsafe extern "C" fn()>,
    remove_mem: Option<unsafe extern "C" fn()>,
    bound_props: Option<unsafe extern "C" fn()>,
}

// The first two fields of pw_core_info are sufficient for admission.
#[repr(C)]
struct CoreInfo {
    id: u32,
    cookie: u32,
}

#[repr(C)]
struct ModuleEvents {
    version: u32,
    destroy: Option<unsafe extern "C" fn(Handle)>,
    free: Option<unsafe extern "C" fn(Handle)>,
    initialized: Option<unsafe extern "C" fn(Handle)>,
    registered: Option<unsafe extern "C" fn(Handle)>,
}

struct Observation {
    cookie: Cell<Option<u32>>,
    error: Cell<Option<c_int>>,
    route_active: Cell<bool>,
    loop_handle: Handle,
    signal: unsafe extern "C" fn(Handle, bool),
}

unsafe extern "C" fn core_info(data: Handle, info: *const CoreInfo) {
    // SAFETY: The listener state is alive until the loop has stopped and the
    // context is destroyed. PipeWire holds the thread-loop lock in callbacks.
    unsafe {
        let observed = &*data.cast::<Observation>();
        if (*info).id == 0 {
            observed.cookie.set(Some((*info).cookie));
            (observed.signal)(observed.loop_handle, false);
        }
    }
}

unsafe extern "C" fn core_error(data: Handle, id: u32, _: c_int, error: c_int, _: *const c_char) {
    if id == 0 && error < 0 {
        // SAFETY: The same listener lifetime and lock apply as in core_info.
        unsafe {
            let observed = &*data.cast::<Observation>();
            exit_active_route(
                observed,
                b"BlackShark playback EQ: PipeWire core disconnected; select a current sink\n",
            );
            observed.error.set(Some(error));
            (observed.signal)(observed.loop_handle, false);
        }
    }
}

unsafe extern "C" fn filter_freed(data: Handle) {
    // SAFETY: The module hook references the live Client observation. Its
    // callback holds the loop lock, like the core listeners.
    unsafe {
        let observed = &*data.cast::<Observation>();
        exit_active_route(
            observed,
            b"BlackShark playback EQ: PipeWire removed the route; select a current sink\n",
        );
    }
}

fn exit_active_route(observed: &Observation, diagnostic: &[u8]) {
    if observed.route_active.get() {
        // PipeWire 1.6.12 can dispatch stale shared-core hooks during filter
        // unload or context destruction after a fatal disconnect. End this
        // dedicated worker in the callback. The kernel closes its connection.
        let _ = rustix::io::write(io::stderr(), diagnostic);
        // SAFETY: This process owns only the one EQ route.
        unsafe { _exit(1) }
    }
}

static MODULE_EVENTS: ModuleEvents = ModuleEvents {
    version: 0,
    destroy: None,
    free: Some(filter_freed),
    initialized: None,
    registered: None,
};

static CORE_EVENTS: CoreEvents = CoreEvents {
    version: 1,
    info: Some(core_info),
    done: None,
    ping: None,
    error: Some(core_error),
    remove_id: None,
    bound_id: None,
    add_mem: None,
    remove_mem: None,
    bound_props: None,
};

struct Client<'a> {
    api: &'a Api,
    loop_handle: NonNull<c_void>,
    context: Option<NonNull<c_void>>,
    started: bool,
    hook: Box<Hook>,
    module_hook: Box<Hook>,
    observed: Box<Observation>,
}

impl<'a> Client<'a> {
    fn new(api: &'a Api) -> io::Result<Self> {
        // SAFETY: All PipeWire operations run in this dedicated worker. The
        // context and listener are installed before the loop thread starts.
        unsafe {
            (api.init)(ptr::null_mut(), ptr::null_mut());
            let Some(loop_handle) =
                NonNull::new((api.new_loop)(c"razinux-eq".as_ptr(), ptr::null()))
            else {
                (api.deinit)();
                return Err(io::Error::other("could not create the PipeWire loop"));
            };
            Ok(Self {
                api,
                loop_handle,
                context: None,
                started: false,
                hook: Box::default(),
                module_hook: Box::default(),
                observed: Box::new(Observation {
                    cookie: Cell::new(None),
                    error: Cell::new(None),
                    route_active: Cell::new(false),
                    loop_handle: loop_handle.as_ptr(),
                    signal: api.signal,
                }),
            })
        }
    }

    fn connect(&mut self) -> io::Result<(NonNull<c_void>, NonNull<c_void>)> {
        // SAFETY: The context owns the core. The hook and callback data are
        // boxed so their addresses stay fixed while registered.
        unsafe {
            let context = required(
                (self.api.new_context)(
                    (self.api.get_loop)(self.loop_handle.as_ptr()),
                    ptr::null_mut(),
                    0,
                ),
                "could not load the PipeWire client configuration",
            )?;
            self.context = Some(context);
            let core = required(
                (self.api.connect)(context.as_ptr(), ptr::null_mut(), 0),
                "could not connect to PipeWire",
            )?;
            (self.api.listen)(
                core.as_ptr(),
                &mut *self.hook,
                &CORE_EVENTS,
                ptr::from_ref(&*self.observed).cast_mut().cast(),
            );
            started((self.api.start)(self.loop_handle.as_ptr()))?;
            self.started = true;
            Ok((context, core))
        }
    }

    fn run(
        &mut self,
        expected: u32,
        arguments: &CStr,
        ready: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let (context, core) = self.connect()?;
        // SAFETY: Both pointers are owned by this client. The loop lock
        // synchronizes every access to the callback state and core.
        unsafe {
            (self.api.lock)(self.loop_handle.as_ptr());
            let result = self.run_locked(context, core, expected, arguments, ready);
            self.observed.route_active.set(false);
            (self.api.unlock)(self.loop_handle.as_ptr());
            result
        }
    }

    unsafe fn run_locked(
        &mut self,
        context: NonNull<c_void>,
        core: NonNull<c_void>,
        expected: u32,
        arguments: &CStr,
        ready: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            self.check_connection()?;
            if let Some(cookie) = self.observed.cookie.get() {
                if cookie != expected {
                    return Err(io::Error::other(
                        "the PipeWire graph changed; select a current sink with razinux audio-sinks",
                    ));
                }
                break;
            }
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "PipeWire did not identify its core",
                ));
            }
            // SAFETY: The caller holds the loop lock. Waiting releases it until
            // the callback signals or the wait expires.
            let seconds = (remaining.as_millis().div_ceil(1000).max(1)) as c_int;
            let result = unsafe { (self.api.timed_wait)(self.loop_handle.as_ptr(), seconds) };
            if result < 0 && io::Error::from_raw_os_error(-result).kind() != io::ErrorKind::TimedOut
            {
                return Err(io::Error::from_raw_os_error(-result));
            }
        }
        // SAFETY: The context and its verified core are still owned by this
        // client. The module uses this registered core for both filter streams.
        unsafe {
            started((self.api.set_object)(
                context.as_ptr(),
                c"PipeWire:Interface:Core".as_ptr(),
                core.as_ptr(),
            ))?;
            let module = required(
                (self.api.load_module)(
                    context.as_ptr(),
                    c"libpipewire-module-filter-chain".as_ptr(),
                    arguments.as_ptr(),
                    ptr::null_mut(),
                ),
                "could not load the PipeWire EQ filter chain",
            )?;
            (self.api.listen_module)(
                module.as_ptr(),
                &mut *self.module_hook,
                &MODULE_EVENTS,
                ptr::from_ref(&*self.observed).cast_mut().cast(),
            );
            ready()?;
            self.observed.route_active.set(true);
            loop {
                self.check_connection()?;
                (self.api.wait)(self.loop_handle.as_ptr());
            }
        }
    }

    fn check_connection(&self) -> io::Result<()> {
        match self.observed.error.get() {
            Some(error) => Err(io::Error::other(format!(
                "PipeWire core disconnected: {}",
                io::Error::from_raw_os_error(-error)
            ))),
            None => Ok(()),
        }
    }
}

impl Drop for Client<'_> {
    fn drop(&mut self) {
        // SAFETY: Stop dispatch first, then destroy the context while the
        // listener and callback state are still alive.
        unsafe {
            if self.started {
                (self.api.stop)(self.loop_handle.as_ptr());
            }
            if let Some(context) = self.context {
                (self.api.destroy_context)(context.as_ptr());
            }
            (self.api.destroy_loop)(self.loop_handle.as_ptr());
            (self.api.deinit)();
        }
    }
}

fn started(result: c_int) -> io::Result<()> {
    if result < 0 {
        Err(io::Error::from_raw_os_error(-result))
    } else {
        Ok(())
    }
}

fn required(handle: Handle, error: &str) -> io::Result<NonNull<c_void>> {
    NonNull::new(handle).ok_or_else(|| io::Error::other(error))
}

pub(super) fn run(
    cookie: u32,
    arguments: &CStr,
    ready: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let api = Api::open()?;
    Client::new(&api)?.run(cookie, arguments, ready)
}
