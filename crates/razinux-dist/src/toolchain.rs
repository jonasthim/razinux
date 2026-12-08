//! The standard library is linked into executables but is outside Cargo's package graph.
use crate::{checksum, copy, fail, regular, write};
use serde_json::json;
use std::{
    env,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::Command,
};
#[derive(Debug, Clone)]
pub struct Toolchain {
    pub version: String,
    pub library_notice: PathBuf,
}
impl Toolchain {
    pub fn installed() -> io::Result<Self> {
        let compiler = env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
        let query = |args: &[&str]| -> io::Result<String> {
            let output = Command::new(&compiler).args(args).output()?;
            if !output.status.success() {
                return Err(fail("cannot inspect build toolchain"));
            }
            String::from_utf8(output.stdout)
                .map(|s| s.trim().to_owned())
                .map_err(fail)
        };
        let version = query(&["--version"])?;
        let root = PathBuf::from(query(&["--print", "sysroot"])?);
        let library_notice = root.join("share/doc/rust/COPYRIGHT-library.html");
        regular(&library_notice)?;
        Ok(Self {
            version,
            library_notice,
        })
    }
    pub(crate) fn collect(&self, output: &Path) -> io::Result<()> {
        regular(&self.library_notice)?;
        let text = std::fs::read_to_string(&self.library_notice)?;
        if text.trim().is_empty() {
            return Err(fail("Rust standard-library notice is empty"));
        }
        let directory = output.join("rust-standard-library");
        copy(
            &self.library_notice,
            &directory.join("COPYRIGHT-library.html"),
            0o644,
        )?;
        let metadata = json!({"rustc":self.version,"file":"COPYRIGHT-library.html","sha256":checksum(&self.library_notice)?,"source":"build toolchain share/doc/rust/COPYRIGHT-library.html","format_documentation":"https://github.com/rust-lang/rust/blob/1.95.0/COPYRIGHT"});
        write(
            &directory.join("notice.json"),
            &serde_json::to_vec_pretty(&metadata).map_err(fail)?,
            0o644,
        )
    }
}
