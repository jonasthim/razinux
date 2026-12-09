//! Guard a hardware worker against loss of its launching parent. Never apply this
//! to the deliberately resident workspace service or the GUI process itself.
use nix::{
    sys::{
        prctl::{get_pdeathsig, set_pdeathsig},
        signal::Signal,
    },
    unistd::getppid,
};
use std::io;
pub fn state() -> io::Result<(u32, bool)> {
    Ok((
        getppid().as_raw() as u32,
        get_pdeathsig()? == Some(Signal::SIGKILL),
    ))
}
pub fn guard(expected: u32) -> io::Result<()> {
    if expected <= 1 || getppid().as_raw() as u32 != expected {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "Launching parent changed before worker startup",
        ));
    }
    set_pdeathsig(Signal::SIGKILL)?;
    let (parent, armed) = state()?;
    if parent != expected || !armed {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "Worker parent guard could not be verified",
        ));
    }
    Ok(())
}
