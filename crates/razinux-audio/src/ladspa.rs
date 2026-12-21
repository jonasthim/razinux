//! LADSPA 1.1 host bindings for prepared stereo processors.
//!
//! Each instance has a fixed settings snapshot and independent channel histories.
//! The audio callback does not allocate or access external configuration.
use crate::{
    BlackSharkEq, BlackSharkEqConfig, GAINS, LEVIATHAN_STEREO_SAMPLE_RATE, LeviathanEqConfig,
    LeviathanStereoProcessor,
    equalizer::{CONFIGURATION_BYTES, LEVIATHAN_CONFIGURATION_BYTES},
};
use std::ffi::{c_char, c_int, c_ulong, c_void};
use std::fs::File;
use std::io::{self, Read};
use std::ptr::{self, NonNull};

const AUDIO_INPUT: c_int = 0x1 | 0x8;
const AUDIO_OUTPUT: c_int = 0x2 | 0x8;
const GAINS_LIMIT: usize = 4096;

type Handle = *mut c_void;
type Port = *mut f32;
type Callback = unsafe extern "C" fn(Handle);

#[repr(C)]
struct PortRange {
    hint: c_int,
    low: f32,
    high: f32,
}

#[repr(C)]
pub struct Descriptor {
    id: c_ulong,
    label: *const c_char,
    properties: c_int,
    name: *const c_char,
    maker: *const c_char,
    copyright: *const c_char,
    port_count: c_ulong,
    port_flags: *const c_int,
    port_names: *const *const c_char,
    port_ranges: *const PortRange,
    implementation_data: *mut c_void,
    instantiate: unsafe extern "C" fn(*const Descriptor, c_ulong) -> Handle,
    connect_port: unsafe extern "C" fn(Handle, c_ulong, Port),
    activate: Option<Callback>,
    run: unsafe extern "C" fn(Handle, c_ulong),
    run_adding: Option<unsafe extern "C" fn(Handle, c_ulong)>,
    set_run_adding_gain: Option<unsafe extern "C" fn(Handle, f32)>,
    deactivate: Option<Callback>,
    cleanup: Callback,
}

// The static descriptor points only to immutable static metadata.
unsafe impl Sync for Descriptor {}

enum StereoProcessor {
    BlackShark(Box<[BlackSharkEq; 2]>),
    Leviathan(Box<LeviathanStereoProcessor>),
}

impl StereoProcessor {
    fn frame(&mut self, input: [f32; 2]) -> [f32; 2] {
        match self {
            Self::BlackShark(channels) => {
                [channels[0].sample(input[0]), channels[1].sample(input[1])]
            }
            Self::Leviathan(processor) => processor.frame(input),
        }
    }

    fn reset(&mut self) {
        match self {
            Self::BlackShark(channels) => {
                for channel in channels.iter_mut() {
                    channel.reset();
                }
            }
            Self::Leviathan(processor) => processor.reset(),
        }
    }
}

struct Instance {
    processor: StereoProcessor,
    input: [Option<NonNull<f32>>; 2],
    output: [Option<NonNull<f32>>; 2],
}

fn read_local_file(variable: &str, limit: usize) -> io::Result<Vec<u8>> {
    let path = std::env::var_os(variable)
        .ok_or_else(|| io::Error::other(format!("{variable} is required")))?;
    let path = std::path::Path::new(&path);
    if !path.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut contents = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut contents)?;
    if contents.len() > limit {
        return Err(io::Error::other("EQ input exceeds its size limit"));
    }
    Ok(contents)
}

fn prepare_blackshark(rate: c_ulong) -> Result<Instance, Box<dyn std::error::Error>> {
    let rate = u32::try_from(rate)?;
    if rate != crate::SAMPLE_RATE {
        return Err(crate::EqError::UnsupportedSampleRate.into());
    }
    let configuration = read_local_file("RAZINUX_EQ_REFERENCE_FILE", CONFIGURATION_BYTES)?;
    let table = BlackSharkEqConfig::from_reference_json(&configuration)?;
    let gains = read_local_file("RAZINUX_EQ_GAINS_FILE", GAINS_LIMIT)?;
    let gains_db: [f32; GAINS] = serde_json::from_slice(&gains)?;
    Ok(Instance {
        processor: StereoProcessor::BlackShark(Box::new([
            table.prepare(gains_db, rate)?,
            table.prepare(gains_db, rate)?,
        ])),
        input: [None; 2],
        output: [None; 2],
    })
}

fn prepare_leviathan(
    rate: c_ulong,
    with_equalizer: bool,
) -> Result<Instance, Box<dyn std::error::Error>> {
    if u32::try_from(rate)? != LEVIATHAN_STEREO_SAMPLE_RATE {
        return Err(io::Error::other("Leviathan stereo playback requires 48 kHz").into());
    }
    let value = std::env::var("RAZINUX_LEVIATHAN_DIALOGUE_LEVEL")?;
    let level = if value == "off" {
        None
    } else {
        Some(value.parse::<u8>()?)
    };
    let mut processor = LeviathanStereoProcessor::new(level)?;
    if with_equalizer {
        let configuration = read_local_file(
            "RAZINUX_LEVIATHAN_REFERENCE_FILE",
            LEVIATHAN_CONFIGURATION_BYTES,
        )?;
        let table = LeviathanEqConfig::from_reference_json(&configuration)?;
        let gains = read_local_file("RAZINUX_LEVIATHAN_GAINS_FILE", GAINS_LIMIT)?;
        let gains_db: [f32; GAINS] = serde_json::from_slice(&gains)?;
        processor = processor.with_equalizer(&table, gains_db)?;
    }
    Ok(Instance {
        processor: StereoProcessor::Leviathan(Box::new(processor)),
        input: [None; 2],
        output: [None; 2],
    })
}

unsafe extern "C" fn instantiate(descriptor: *const Descriptor, rate: c_ulong) -> Handle {
    let (result, name) = if ptr::eq(descriptor, &LEVIATHAN_DESCRIPTOR) {
        (prepare_leviathan(rate, false), "Leviathan stereo")
    } else if ptr::eq(descriptor, &LEVIATHAN_EQ_DESCRIPTOR) {
        (prepare_leviathan(rate, true), "Leviathan stereo EQ")
    } else if ptr::eq(descriptor, &BLACKSHARK_DESCRIPTOR) {
        (prepare_blackshark(rate), "BlackShark EQ")
    } else {
        return ptr::null_mut();
    };
    match result {
        Ok(instance) => Box::into_raw(Box::new(instance)).cast(),
        Err(error) => {
            // Instantiation runs outside the audio callback.
            use std::io::Write;
            let _ = writeln!(io::stderr().lock(), "Razinux {name}: {error}");
            ptr::null_mut()
        }
    }
}

unsafe extern "C" fn connect_port(handle: Handle, port: c_ulong, data: Port) {
    // The host serialises callbacks for each live instance.
    let instance = unsafe { &mut *handle.cast::<Instance>() };
    match port {
        0..=1 => instance.input[port as usize] = NonNull::new(data),
        2..=3 => instance.output[port as usize - 2] = NonNull::new(data),
        _ => {}
    }
}

unsafe extern "C" fn activate(handle: Handle) {
    let instance = unsafe { &mut *handle.cast::<Instance>() };
    instance.processor.reset();
}

unsafe extern "C" fn run(handle: Handle, frames: c_ulong) {
    let instance = unsafe { &mut *handle.cast::<Instance>() };
    let ([Some(left_in), Some(right_in)], [Some(left_out), Some(right_out)]) =
        (instance.input, instance.output)
    else {
        return;
    };
    for index in 0..frames as usize {
        // The host may reuse input buffers for output. Read both before writing
        // without creating aliased Rust references into those buffers.
        let l_sample = unsafe { left_in.as_ptr().add(index).read() };
        let r_sample = unsafe { right_in.as_ptr().add(index).read() };
        let [left, right] = instance.processor.frame([l_sample, r_sample]);
        unsafe {
            left_out.as_ptr().add(index).write(left);
            right_out.as_ptr().add(index).write(right);
        }
    }
}

unsafe extern "C" fn cleanup(handle: Handle) {
    drop(unsafe { Box::from_raw(handle.cast::<Instance>()) });
}

struct PortNames([*const c_char; 4]);
// Each entry points at an immutable static C string.
unsafe impl Sync for PortNames {}

static PORT_NAMES: PortNames = PortNames([
    c"Input L".as_ptr(),
    c"Input R".as_ptr(),
    c"Output L".as_ptr(),
    c"Output R".as_ptr(),
]);
static PORT_RANGES: [PortRange; 4] = [const {
    PortRange {
        hint: 0,
        low: 0.0,
        high: 0.0,
    }
}; 4];
static BLACKSHARK_DESCRIPTOR: Descriptor = Descriptor {
    id: 8_320_011,
    label: c"razinux_blackshark_eq".as_ptr(),
    properties: 0,
    name: c"Razinux BlackShark playback EQ".as_ptr(),
    maker: c"Razinux".as_ptr(),
    copyright: c"MIT".as_ptr(),
    port_count: 4,
    port_flags: [AUDIO_INPUT, AUDIO_INPUT, AUDIO_OUTPUT, AUDIO_OUTPUT].as_ptr(),
    port_names: PORT_NAMES.0.as_ptr(),
    port_ranges: PORT_RANGES.as_ptr(),
    implementation_data: ptr::null_mut(),
    instantiate,
    connect_port,
    activate: Some(activate),
    run,
    run_adding: None,
    set_run_adding_gain: None,
    deactivate: None,
    cleanup,
};

static LEVIATHAN_DESCRIPTOR: Descriptor = Descriptor {
    id: 8_320_012,
    label: c"razinux_leviathan_stereo".as_ptr(),
    properties: 0,
    name: c"Razinux Leviathan stereo centre focus".as_ptr(),
    maker: c"Razinux".as_ptr(),
    copyright: c"MIT".as_ptr(),
    port_count: 4,
    port_flags: [AUDIO_INPUT, AUDIO_INPUT, AUDIO_OUTPUT, AUDIO_OUTPUT].as_ptr(),
    port_names: PORT_NAMES.0.as_ptr(),
    port_ranges: PORT_RANGES.as_ptr(),
    implementation_data: ptr::null_mut(),
    instantiate,
    connect_port,
    activate: Some(activate),
    run,
    run_adding: None,
    set_run_adding_gain: None,
    deactivate: None,
    cleanup,
};

static LEVIATHAN_EQ_DESCRIPTOR: Descriptor = Descriptor {
    id: 8_320_013,
    label: c"razinux_leviathan_stereo_eq".as_ptr(),
    name: c"Razinux Leviathan stereo EQ and centre focus".as_ptr(),
    ..LEVIATHAN_DESCRIPTOR
};

#[unsafe(no_mangle)]
pub extern "C" fn ladspa_descriptor(index: c_ulong) -> *const Descriptor {
    match index {
        0 => &BLACKSHARK_DESCRIPTOR,
        1 => &LEVIATHAN_DESCRIPTOR,
        2 => &LEVIATHAN_EQ_DESCRIPTOR,
        _ => ptr::null(),
    }
}
