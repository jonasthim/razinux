//! Inert sysfs files and /dev/null metadata; not actual input-source acceptance.
use super::{
    native::{collect, read_attribute, read_capability, read_dev, read_id, read_source},
    *,
};
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "rz-source-fields-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        Self::create(p).unwrap()
    }
    fn create(p: PathBuf) -> io::Result<Self> {
        fs::create_dir(&p)?;
        let fixture = Self(p.clone());
        fs::create_dir_all(p.join("device/id"))?;
        fs::create_dir(p.join("device/capabilities")).unwrap();
        for (key, value) in [
            ("bustype", "0006\n"),
            ("vendor", "0000\n"),
            ("product", "0000\n"),
            ("version", "0001\n"),
        ] {
            fs::write(p.join("device/id").join(key), value).unwrap();
        }
        // /dev/null stands in only for character-node lstat. No ioctl/event
        // read is made and this fixture is not a real kernel input source.
        let n = fs::metadata("/dev/null").unwrap();
        fs::write(
            p.join("dev"),
            format!(
                "{}:{}\n",
                nix::sys::stat::major(n.rdev()),
                nix::sys::stat::minor(n.rdev())
            ),
        )
        .unwrap();
        fs::write(p.join("device/name"), b"authored\nline\n\n").unwrap();
        fs::write(p.join("device/phys"), b"slot\xff\n").unwrap();
        for key in ["ev", "key", "rel", "abs", "msc", "led", "snd", "ff", "sw"] {
            fs::write(p.join("device/capabilities").join(key), b"0\n").unwrap();
        }
        fs::write(
            p.join("device/capabilities/key"),
            b"8000000000000000 0 0 0 0 0 0 10000 0 0 0 40000000\n",
        )
        .unwrap();
        Ok(fixture)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn one_sysfs_lf_is_removed_without_changing_authored_or_non_utf8_bytes() {
    let f = Fixture::new();
    assert_eq!(
        read_attribute(&f.0.join("device/name")).unwrap(),
        b"authored\nline\n"
    );
    assert_eq!(
        read_attribute(&f.0.join("device/phys")).unwrap(),
        b"slot\xff"
    );
    fs::write(f.0.join("field"), [vec![255; 256], vec![b'\n']].concat()).unwrap();
    assert_eq!(read_attribute(&f.0.join("field")).unwrap(), vec![255; 256]);
    fs::write(f.0.join("field"), [vec![255; 257], vec![b'\n']].concat()).unwrap();
    assert!(read_attribute(&f.0.join("field")).is_err());
    fs::write(f.0.join("field"), b"missing framing LF").unwrap();
    assert!(read_attribute(&f.0.join("field")).is_err());
}

#[test]
fn identities_and_device_numbers_require_complete_unambiguous_kernel_text() {
    let f = Fixture::new();
    assert_eq!(read_id(&f.0.join("device/id/bustype")).unwrap(), 6);
    for bad in ["00006\n", "0006\n\n", " 006\n", "zzzz\n"] {
        fs::write(f.0.join("bad"), bad).unwrap();
        assert!(read_id(&f.0.join("bad")).is_err());
    }
    fs::write(f.0.join("number"), b"13:66\n").unwrap();
    assert_eq!(read_dev(&f.0.join("number")).unwrap(), (13, 66));
    for bad in ["13:66:0\n", "-1:66\n", "13: 66\n", "13:\n"] {
        fs::write(f.0.join("number"), bad).unwrap();
        assert!(read_dev(&f.0.join("number")).is_err());
    }
}

#[test]
fn optional_bad_fields_are_unavailable_while_other_source_metadata_survives() {
    let f = Fixture::new();
    let source = read_source(&f.0, Path::new("/dev/null")).unwrap();
    assert_eq!(source.name.as_deref(), Some(b"authored\nline\n".as_slice()));
    assert_eq!(source.phys.as_deref(), Some(b"slot\xff".as_slice()));
    assert_eq!(
        source.capabilities.key.as_deref(),
        Some(b"8000000000000000 0 0 0 0 0 0 10000 0 0 0 40000000".as_slice())
    );
    fs::write(
        f.0.join("device/name"),
        [vec![b'a'; 257], vec![b'\n']].concat(),
    )
    .unwrap();
    fs::remove_file(f.0.join("device/phys")).unwrap();
    fs::write(f.0.join("device/capabilities/key"), b"not hex\n").unwrap();
    let source = read_source(&f.0, Path::new("/dev/null")).unwrap();
    assert!(source.name.is_none() && source.phys.is_none() && source.capabilities.key.is_none());
    assert_eq!(source.selection.identity.bus, 6);
    fs::write(f.0.join("dev"), b"13:66\n").unwrap();
    assert!(read_source(&f.0, Path::new("/dev/null")).is_err());
}

#[test]
fn raw_capability_word_layout_is_preserved_instead_of_normalised_or_interpreted() {
    let f = Fixture::new();
    let p = f.0.join("mask");
    fs::write(&p, b"0000000000000001  0 f\n").unwrap();
    assert_eq!(
        read_capability(&p).as_deref(),
        Some(b"0000000000000001  0 f".as_slice())
    );
    for bad in ["g\n", "1\t2\n", "\n", "1\n2\n"] {
        fs::write(&p, bad).unwrap();
        assert!(read_capability(&p).is_none());
    }
}

fn inert_source(path: &Path) -> InputSource {
    InputSource {
        selection: InputSelection::new(
            path,
            crate::input_capture::InputIdentity {
                bus: 6,
                vendor: 0,
                product: 0,
                version: 1,
            },
            InputNodeStamp {
                filesystem: 6,
                inode: 137,
                device: 3394,
            },
        )
        .unwrap(),
        name: None,
        phys: None,
        capabilities: RawInputCapabilities::default(),
    }
}
#[test]
fn scanner_bounds_successful_observations_before_accumulating_an_oversized_snapshot() {
    let f = Fixture::new();
    let root = f.0.join("catalogue");
    fs::create_dir(&root).unwrap();
    for i in 0..300 {
        fs::write(root.join(format!("event{i}")), b"").unwrap();
    }
    // Replace only the slow per-source kernel observation; exercise the real
    // directory scan, count bound, accumulation and failure boundary.
    let mut reads = 0;
    let result = collect(&root, &f.0, |_, path| {
        reads += 1;
        Ok(inert_source(path))
    });
    assert!(result.is_err());
    assert_eq!(
        reads, 257,
        "Scanner kept observing beyond the source overflow probe"
    );
}
#[test]
fn scanner_keeps_partial_failure_explicit_and_sorts_only_observed_source_paths() {
    let f = Fixture::new();
    let root = f.0.join("catalogue");
    fs::create_dir(&root).unwrap();
    for name in ["event2", "event10", "event0", "input4"] {
        fs::write(root.join(name), b"").unwrap();
    }
    let result = collect(&root, &f.0, |_, path| {
        if path.file_name().unwrap() == "event2" {
            Err(std::io::Error::other("disappeared fixture"))
        } else {
            Ok(inert_source(path))
        }
    })
    .unwrap();
    assert_eq!(result.unavailable_entries, 1);
    assert_eq!(
        result
            .sources
            .iter()
            .map(
                |s| Path::new(std::ffi::OsStr::from_bytes(&s.selection.path))
                    .file_name()
                    .unwrap()
                    .to_owned()
            )
            .collect::<Vec<_>>(),
        ["event0", "event10"]
    );
}

#[test]
fn fixture_collision_never_adopts_or_removes_existing_contents() {
    let parent = std::env::temp_dir().join(format!(
        "rz-source-collision-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&parent).unwrap();
    let path = parent.join("occupied");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("unrelated"), b"preserve").unwrap();
    let result = Fixture::create(path.clone());
    assert!(result.is_err(), "an existing fixture root must be rejected");
    assert_eq!(fs::read(path.join("unrelated")).unwrap(), b"preserve");
    fs::remove_dir_all(parent).unwrap();
}
