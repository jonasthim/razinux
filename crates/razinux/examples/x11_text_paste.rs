use std::{
    env,
    io::{self, Read, Write},
    process::ExitCode,
};

use razinux::x11_text_paste::X11TextClipboard;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<ExitCode> {
    if env::args().skip(1).ne(["--consent"]) {
        return Err(io::Error::other(
            "Usage: x11_text_paste --consent < text.txt",
        ));
    }
    let display = env::var("DISPLAY").map_err(io::Error::other)?;
    if env::var_os("WAYLAND_DISPLAY").is_some()
        || env::var("XDG_SESSION_TYPE").is_ok_and(|session| session != "x11")
    {
        return Err(io::Error::other("The lab requires a native X11 session"));
    }
    let mut text = String::new();
    io::stdin().take(65_537).read_to_string(&mut text)?;
    let mut clipboard = X11TextClipboard::connect(&display)?;
    let result = clipboard.paste(&text);
    match &result {
        Ok(clipboard) => println!("{clipboard:?}"),
        Err(error) => eprintln!("{error}"),
    }
    io::stdout().flush()?;
    // Stay alive so the restored selection is available to other applications.
    clipboard.serve_until_replaced()?;
    Ok(if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
