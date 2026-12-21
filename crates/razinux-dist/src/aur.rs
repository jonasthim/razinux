//! Release-pinned binary AUR recipe; publishing is a separate authenticated step.
use crate::{checksum, copy, write};
use std::{io, path::Path};

pub(crate) fn stage(
    source: &Path,
    destination: &Path,
    version: &str,
    arch_version: &str,
    native_archive: &Path,
) -> io::Result<()> {
    let name = native_archive.file_name().unwrap().to_str().unwrap();
    let hash = checksum(native_archive)?;
    let url = "https://github.com/jonasthim/razinux";
    let fields = [
        (
            "pkgdesc",
            vec![
                "Independent Rust configuration app for Razer peripherals (development preview)"
                    .to_owned(),
            ],
        ),
        ("pkgver", vec![arch_version.to_owned()]),
        ("pkgrel", vec!["1".to_owned()]),
        ("url", vec![url.to_owned()]),
        ("install", vec!["razinux.install".to_owned()]),
        ("arch", vec!["x86_64".to_owned()]),
        ("license", vec!["MIT".to_owned()]),
        ("makedepends", vec!["libarchive".to_owned()]),
        (
            "depends",
            [
                "glibc>=2.39",
                "gcc-libs",
                "systemd",
                "systemd-libs",
                "libx11",
                "libxcursor",
                "libxi",
                "libxkbcommon",
                "libxkbcommon-x11",
                "wayland",
                "libglvnd",
                "polkit",
            ]
            .map(str::to_owned)
            .to_vec(),
        ),
        (
            "optdepends",
            [
                "pipewire: Playback audio processing",
                "wireplumber>=0.5.18: Selected-sink playback routing",
            ]
            .map(str::to_owned)
            .to_vec(),
        ),
        ("provides", vec![format!("razinux={arch_version}")]),
        (
            "conflicts",
            vec!["razinux".to_owned(), "razinux-git".to_owned()],
        ),
        ("options", vec!["!strip".to_owned()]),
        (
            "source",
            vec![format!("{url}/releases/download/v{version}/{name}")],
        ),
        ("noextract", vec![name.to_owned()]),
        ("sha256sums", vec![hash]),
    ];
    let mut recipe = String::from(
        "# Maintainer: Razinux contributors\n# Installs exact tested release bytes; no source rebuild or host installation.\npkgname=razinux-bin\n",
    );
    let mut srcinfo = String::from("pkgbase = razinux-bin\n");
    for (field, values) in fields {
        let quoted = values
            .iter()
            .map(|v| format!("'{v}'"))
            .collect::<Vec<_>>()
            .join(" ");
        if matches!(field, "pkgdesc" | "pkgver" | "pkgrel" | "url" | "install") {
            recipe.push_str(&format!("{field}={quoted}\n"));
        } else {
            recipe.push_str(&format!("{field}=({quoted})\n"));
        }
        for value in values {
            srcinfo.push_str(&format!("\t{field} = {value}\n"));
        }
    }
    recipe.push_str(&format!(
        "\npackage() {{\n    bsdtar -xf \"$srcdir/{name}\" -C \"$pkgdir\" usr\n}}\n"
    ));
    srcinfo.push_str("\npkgname = razinux-bin\n");
    write(&destination.join("PKGBUILD"), recipe.as_bytes(), 0o644)?;
    write(&destination.join(".SRCINFO"), srcinfo.as_bytes(), 0o644)?;
    copy(
        &source.join("packaging/arch/razinux.install"),
        &destination.join("razinux.install"),
        0o644,
    )
}
