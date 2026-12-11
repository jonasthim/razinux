//! An ordinary-user desktop login entry, changed only by the Settings toggle.
use crate::{atomic_files, workspace_connection::in_appimage};
use rustix::fs::{self, Mode, OFlags};
use std::{
    env,
    fs::File,
    io::{ErrorKind, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

const ENTRY_NAME: &str = "org.razinux.Razinux.desktop";
const ENTRY_HEADER: &str =
    "[Desktop Entry]\nType=Application\nName=Razinux\nTerminal=false\nX-Razinux-Managed=true\n";
const APPIMAGE_OPTION: &str = " --appimage-extract-and-run";
const MAX_ENTRY_SIZE: usize = 8192;
const EXTERNAL_ENTRY: &str = "This login entry is managed outside Razinux.";

#[derive(Clone)]
struct Registration {
    file: PathBuf,
    entry: String,
}

impl Registration {
    fn new(config: PathBuf, executable: &Path, appimage: bool) -> Result<Self, String> {
        Ok(Self {
            file: config.join("autostart").join(ENTRY_NAME),
            entry: desktop_entry(executable, appimage)?,
        })
    }

    fn discover() -> Result<Self, String> {
        let config = absolute_env("XDG_CONFIG_HOME")
            .or_else(|| absolute_env("HOME").map(|home| home.join(".config")))
            .ok_or("The desktop configuration directory is unavailable.")?;
        let current = env::current_exe().map_err(|error| error.to_string())?;
        let appimage = in_appimage(&current, env::var_os("APPDIR").as_deref());
        let launcher = if appimage {
            absolute_env("APPIMAGE").ok_or("The original Razinux AppImage is unavailable.")?
        } else {
            current
        };
        if !std::fs::metadata(&launcher)
            .is_ok_and(|info| info.is_file() && info.permissions().mode() & 0o111 != 0)
        {
            return Err("The Razinux launcher is unavailable.".into());
        }
        Self::new(config, &launcher, appimage)
    }

    fn enabled(&self) -> Result<bool, String> {
        let fd = match fs::open(
            &self.file,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        ) {
            Ok(fd) => fd,
            Err(rustix::io::Errno::NOENT) => return Ok(false),
            Err(rustix::io::Errno::LOOP) => return Err(EXTERNAL_ENTRY.into()),
            Err(error) => return Err(error.to_string()),
        };
        let file = File::from(fd);
        let info = file.metadata().map_err(|error| error.to_string())?;
        if !info.is_file() || info.len() > MAX_ENTRY_SIZE as u64 {
            return Err(EXTERNAL_ENTRY.into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_ENTRY_SIZE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        match std::str::from_utf8(&bytes) {
            Ok(value) if managed_entry(value) => Ok(true),
            _ => Err(EXTERNAL_ENTRY.into()),
        }
    }

    fn set(&self, desired: bool) -> Result<(), String> {
        let directory = self.file.parent().expect("autostart directory");
        if desired {
            std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        } else if !self.enabled()? {
            return Ok(());
        }
        let lock_path = directory.join(".razinux-login.lock");
        let fd = fs::open(
            lock_path,
            OFlags::WRONLY | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )
        .map_err(|error| error.to_string())?;
        let lock = File::from(fd);
        if !lock
            .metadata()
            .map_err(|error| error.to_string())?
            .is_file()
        {
            return Err("The login entry lock is unavailable.".into());
        }
        lock.lock().map_err(|error| error.to_string())?;

        match (self.enabled()?, desired) {
            (false, true) => atomic_files::write(&self.file, self.entry.as_bytes(), false),
            (true, false) => match std::fs::remove_file(&self.file) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.to_string()),
            },
            _ => Ok(()),
        }
    }
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn desktop_entry(executable: &Path, appimage: bool) -> Result<String, String> {
    let path = executable
        .to_str()
        .filter(|path| {
            executable.is_absolute()
                && path
                    .chars()
                    .all(|char| !char.is_control() && !matches!(char, '=' | '\\'))
        })
        .ok_or("The Razinux launcher path cannot be stored in a desktop entry.")?;
    let mut exec = String::new();
    for char in path.chars() {
        match char {
            '"' | '$' | '`' => {
                exec.push_str("\\\\");
                exec.push(char);
            }
            '%' => exec.push_str("%%"),
            _ => exec.push(char),
        }
    }
    let try_exec = path.replace(' ', "\\s");
    // With a fixed executable in Exec, the XDG generator can validate a portable
    // path with a literal percent via TryExec before its unit expands %%.
    let argument = if appimage { APPIMAGE_OPTION } else { "" };
    Ok(format!(
        "{ENTRY_HEADER}TryExec={try_exec}\nExec=/usr/bin/env -- \"{exec}\"{argument}\n"
    ))
}

fn managed_entry(value: &str) -> bool {
    let Some((launcher, exec)) = value
        .strip_prefix(ENTRY_HEADER)
        .and_then(|body| body.strip_prefix("TryExec="))
        .and_then(|body| body.split_once('\n'))
    else {
        return false;
    };
    let mut path = String::new();
    let mut chars = launcher.chars();
    while let Some(char) = chars.next() {
        match char {
            '\\' => match chars.next() {
                Some('s') => path.push(' '),
                _ => return false,
            },
            _ => path.push(char),
        }
    }
    let appimage = exec.trim_end_matches('\n').ends_with(APPIMAGE_OPTION);
    desktop_entry(Path::new(&path), appimage).is_ok_and(|generated| generated == value)
}

pub(crate) struct Control {
    registration: Option<Registration>,
    status: Result<bool, String>,
    worker: Option<atomic_files::Job>,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            registration: None,
            status: Err("Start at login is available in the native desktop.".into()),
            worker: None,
        }
    }
}

impl Control {
    pub(crate) fn configure(&mut self) {
        match Registration::discover() {
            Ok(registration) => {
                self.status = registration.enabled();
                self.registration = Some(registration);
            }
            Err(error) => self.status = Err(error),
        }
    }

    pub(crate) fn refresh(&mut self) {
        if let Some(registration) = &self.registration {
            self.status = registration.enabled();
        }
    }

    pub(crate) fn status(&self) -> Result<bool, &str> {
        self.status.as_ref().copied().map_err(String::as_str)
    }

    pub(crate) fn pending(&self) -> bool {
        self.worker.is_some()
    }

    pub(crate) fn set(&mut self, value: bool) -> Result<(), String> {
        let registration = self
            .registration
            .clone()
            .ok_or("The login entry is unavailable.")?;
        self.worker = Some(atomic_files::Job::spawn(move || registration.set(value))?);
        Ok(())
    }

    pub(crate) fn poll(&mut self) -> Option<Result<(), String>> {
        let result = self.worker.as_ref()?.poll()?;
        self.worker = None;
        self.refresh();
        Some(result)
    }

    pub(crate) fn finish(&mut self) -> Option<Result<(), String>> {
        self.worker.take().map(atomic_files::Job::finish)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let path =
                env::temp_dir().join(format!("rz-login-{}", razinux_core::ProfileId::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn registration(&self) -> Registration {
            Registration::new(self.0.clone(), Path::new("/usr/bin/razinux-gui"), false).unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn only_the_managed_entry_is_created_and_removed() {
        let fixture = Fixture::new();
        let startup = fixture.registration();
        assert!(!startup.enabled().unwrap());
        assert!(!startup.file.parent().unwrap().exists());
        startup.set(false).unwrap();
        assert!(!startup.file.parent().unwrap().exists());

        startup.set(true).unwrap();
        startup.set(true).unwrap();
        assert!(startup.enabled().unwrap());
        let next = Registration::new(
            fixture.0.clone(),
            Path::new("/portable/Razinux.AppImage"),
            true,
        )
        .unwrap();
        assert!(next.enabled().unwrap());
        next.set(false).unwrap();
        assert!(!startup.file.exists());
    }

    #[test]
    fn an_external_entry_or_link_is_preserved() {
        let fixture = Fixture::new();
        let startup = fixture.registration();
        fs::create_dir(startup.file.parent().unwrap()).unwrap();
        let manual = format!("{}Hidden=true\n", startup.entry);
        fs::write(&startup.file, &manual).unwrap();
        assert_eq!(startup.enabled(), Err(EXTERNAL_ENTRY.into()));
        assert!(startup.set(true).is_err());
        assert!(startup.set(false).is_err());
        assert_eq!(fs::read_to_string(&startup.file).unwrap(), manual);

        fs::remove_file(&startup.file).unwrap();
        let other = fixture.0.join("other.desktop");
        fs::write(&other, &startup.entry).unwrap();
        symlink(&other, &startup.file).unwrap();
        assert!(startup.set(true).is_err());
        assert!(startup.set(false).is_err());
        assert_eq!(fs::read_link(&startup.file).unwrap(), other);
    }

    #[test]
    fn portable_and_appimage_paths_round_trip_without_field_substitution() {
        let executable = Path::new("/home/user/Portable razinux% build$` \"é\".AppImage");
        let entry = desktop_entry(executable, true).unwrap();
        assert!(managed_entry(&entry));
        assert!(entry.contains(r#"TryExec=/home/user/Portable\srazinux%\sbuild$`\s"é".AppImage"#));
        assert!(entry.contains(r#"Exec=/usr/bin/env -- "/home/user/Portable razinux%% build\\$\\` \\"é\\".AppImage" --appimage-extract-and-run"#));
        assert!(desktop_entry(Path::new("/tmp/invalid\nkey"), false).is_err());
        assert!(desktop_entry(Path::new("/tmp/back\\slash"), false).is_err());
        assert!(desktop_entry(Path::new("/tmp/invalid=exec"), false).is_err());
    }
}
