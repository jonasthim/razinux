//! Unsigned RPM from the same native payload, with fixed source timestamps.
use crate::{fail, files};
use rpm::{
    BuildConfig, CompressionWithLevel, Dependency, FileOptions, PackageBuilder, Scriptlet,
    Timestamp,
};
use std::{
    collections::BTreeSet,
    fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

pub(crate) fn assemble(
    source: &Path,
    native: &Path,
    output: &Path,
    version: &str,
    epoch: u32,
) -> io::Result<()> {
    let rpm_version = version.replacen('-', "~", 1);
    let mut builder = PackageBuilder::new(
        "razinux",
        &rpm_version,
        "MIT",
        "x86_64",
        "Independent Rust configuration app for Razer peripherals",
    );
    builder.using_config(BuildConfig::v4().source_date(epoch).compression(CompressionWithLevel::Gzip(9)))
        .release("1")
        .url("https://github.com/jonasthim/razinux")
        .description("Independent Razer device configuration preview. Physical controls and full Synapse compatibility remain in development.")
        .requires(Dependency::greater_eq("glibc", "2.39"));
    for name in [
        "libgcc",
        "systemd-udev",
        "polkit",
        "libX11",
        "libX11-xcb",
        "libXcursor",
        "libXi",
        "libXrender",
        "libxcb",
        "libxkbcommon",
        "libxkbcommon-x11",
        "libwayland-client",
        "libwayland-egl",
        "libglvnd-egl",
        "libglvnd-glx",
    ] {
        builder.requires(Dependency::any(name));
    }
    builder
        .recommends(Dependency::any("mesa-dri-drivers"))
        .recommends(Dependency::any("xdg-desktop-portal"))
        .suggests(Dependency::any("pipewire-utils"))
        .suggests(Dependency::greater_eq("wireplumber", "0.5.18"))
        .requires(Dependency::script_post("systemd-udev"))
        .requires(Dependency::script_postun("systemd-udev"));
    builder
        .post_install_script(
            Scriptlet::new(fs::read_to_string(
                source.join("packaging/rpm/postinstall"),
            )?)
            .prog(vec!["/bin/sh"]),
        )
        .post_uninstall_script(
            Scriptlet::new(fs::read_to_string(
                source.join("packaging/rpm/postuninstall"),
            )?)
            .prog(vec!["/bin/sh"]),
        );
    let owned_roots = [
        Path::new("usr/share/licenses/razinux"),
        Path::new("usr/share/doc/razinux"),
        Path::new("usr/lib/razinux"),
    ];
    let mut directories = BTreeSet::new();
    for name in files(native)? {
        if !name.starts_with("usr") {
            return Err(fail("RPM payload must contain only native usr files"));
        }
        let path = native.join(&name);
        let destination = format!("/{}", name.display());
        let mode = (fs::metadata(&path)?.permissions().mode() & 0o777) as u16;
        let mut options = FileOptions::new(destination)
            .permissions(mode)
            .modified_at(Timestamp(epoch))
            .user("root")
            .group("root");
        if name.starts_with(owned_roots[0]) {
            options = options.license();
        }
        if name.starts_with(owned_roots[1]) {
            options = options.doc();
        }
        builder.with_file(&path, options).map_err(fail)?;
        for root in owned_roots {
            if name.starts_with(root) {
                let mut directory = name.parent();
                while let Some(parent) = directory.filter(|p| p.starts_with(root)) {
                    directories.insert(PathBuf::from(parent));
                    directory = parent.parent();
                }
            }
        }
    }
    for directory in directories {
        builder
            .with_dir_entry(
                FileOptions::dir(format!("/{}", directory.display()))
                    .permissions(0o755)
                    .modified_at(Timestamp(epoch)),
            )
            .map_err(fail)?;
    }
    let package = builder.build().map_err(fail)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.set_permissions(fs::Permissions::from_mode(0o644))?;
    package.write(&mut file).map_err(fail)
}
