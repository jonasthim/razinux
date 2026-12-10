//! Private filesystem fixtures and /dev/null only; never an input event device.
use razinux_platform::{
    input_capture::{InputIdentity, LinuxInput},
    input_sources::{
        InputInventory, InputNodeStamp, InputSelection, InputSource, RawInputCapabilities,
        discover_input_sources,
    },
};
use std::{
    fs,
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, symlink},
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-input-sources-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        fs::create_dir(p.join("sys")).unwrap();
        fs::create_dir(p.join("nodes")).unwrap();
        Self(p)
    }
    fn source(&self, name: &str) {
        let path = self.0.join("sys").join(name);
        fs::create_dir_all(path.join("device/id")).unwrap();
        for (key, value) in [
            ("bustype", "0006\n"),
            ("vendor", "0000\n"),
            ("product", "0000\n"),
            ("version", "0001\n"),
        ] {
            fs::write(path.join("device/id").join(key), value).unwrap();
        }
        fs::write(path.join("dev"), "13:66\n").unwrap();
        fs::write(
            self.0.join("nodes").join(name),
            b"inert regular file, not input",
        )
        .unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn identity() -> InputIdentity {
    InputIdentity {
        bus: 6,
        vendor: 0,
        product: 0,
        version: 1,
    }
}
fn source(path: &[u8]) -> InputSource {
    InputSource {
        selection: InputSelection {
            path: path.to_vec(),
            identity: identity(),
            node: InputNodeStamp {
                filesystem: 6,
                inode: 137,
                device: 3394,
            },
        },
        name: Some(b"authored\nline\n\xff".to_vec()),
        phys: None,
        capabilities: RawInputCapabilities {
            ev: Some(b"7".to_vec()),
            key: Some(b"8000000000000000 0 0 0 0 0 0 10000 0 0 0 40000000".to_vec()),
            rel: Some(b"103".to_vec()),
            ..Default::default()
        },
    }
}

#[test]
fn selections_keep_lossless_byte_paths_and_require_bounded_absolute_paths() {
    let node = InputNodeStamp {
        filesystem: 6,
        inode: 137,
        device: 3394,
    };
    let p = Path::new(std::ffi::OsStr::from_bytes(b"/input-\xff"));
    let selection = InputSelection::new(p, identity(), node).unwrap();
    assert_eq!(selection.path, b"/input-\xff");
    assert_eq!(selection.node, node);
    for path in [
        Vec::new(),
        b"relative".to_vec(),
        b"/a\0b".to_vec(),
        vec![b'/'; 513],
    ] {
        assert!(
            InputSelection {
                path,
                identity: identity(),
                node
            }
            .validate()
            .is_err()
        );
    }
}

#[test]
fn catalogue_validation_preserves_raw_metadata_and_rejects_bad_or_duplicate_sources() {
    let valid = source(b"/dev/input/event2");
    valid.validate().unwrap();
    assert_eq!(
        valid.name.as_deref(),
        Some(b"authored\nline\n\xff".as_slice())
    );
    InputInventory {
        sources: vec![source(b"/dev/input/event1"), valid.clone()],
        unavailable_entries: 0,
    }
    .validate()
    .unwrap();
    for sources in [
        vec![valid.clone(), valid.clone()],
        vec![valid.clone(), source(b"/dev/input/event1")],
        vec![valid.clone(); 257],
    ] {
        assert!(
            InputInventory {
                sources,
                unavailable_entries: 0
            }
            .validate()
            .is_err()
        );
    }
    assert!(
        InputInventory {
            sources: vec![],
            unavailable_entries: 1025
        }
        .validate()
        .is_err()
    );
    let mut bad = valid.clone();
    bad.name = Some(vec![255; 257]);
    assert!(bad.validate().is_err());
    for mask in [
        b"g".to_vec(),
        b"\n".to_vec(),
        Vec::new(),
        vec![b'f'; 257],
        b"1\t2".to_vec(),
    ] {
        let mut bad = valid.clone();
        bad.capabilities.key = Some(mask);
        assert!(bad.validate().is_err());
    }
}

#[test]
fn scanner_reports_unavailable_regular_and_symlink_nodes_and_root_errors() {
    let f = Fixture::new();
    f.source("event2");
    f.source("event3");
    fs::remove_file(f.0.join("nodes/event3")).unwrap();
    symlink(f.0.join("nodes/event2"), f.0.join("nodes/event3")).unwrap();
    fs::create_dir(f.0.join("sys/input4")).unwrap();
    let result = discover_input_sources(&f.0.join("sys"), &f.0.join("nodes")).unwrap();
    assert!(result.sources.is_empty());
    assert_eq!(result.unavailable_entries, 2);
    assert!(discover_input_sources(&f.0.join("missing"), &f.0.join("nodes")).is_err());
    assert!(discover_input_sources(Path::new("relative"), &f.0.join("nodes")).is_err());
}

#[test]
fn scan_bound_fails_instead_of_returning_a_healthy_empty_snapshot() {
    let f = Fixture::new();
    for i in 0..1025 {
        fs::write(f.0.join("sys").join(format!("other{i}")), b"").unwrap();
    }
    assert!(discover_input_sources(&f.0.join("sys"), &f.0.join("nodes")).is_err());
}

#[test]
fn native_open_rejects_changed_node_stamp_before_attempting_evdev_identity() {
    let metadata = fs::metadata("/dev/null").unwrap();
    let stamp = InputNodeStamp::from_metadata(&metadata);
    assert_eq!(
        (stamp.filesystem, stamp.inode, stamp.device),
        (metadata.dev(), metadata.ino(), metadata.rdev())
    );
    for node in [
        InputNodeStamp {
            filesystem: stamp.filesystem ^ 1,
            ..stamp
        },
        InputNodeStamp {
            inode: stamp.inode ^ 1,
            ..stamp
        },
        InputNodeStamp {
            device: stamp.device ^ 1,
            ..stamp
        },
    ] {
        let selection = InputSelection::new(Path::new("/dev/null"), identity(), node).unwrap();
        let error = match LinuxInput::open(&selection) {
            Ok(_) => panic!("null must not become an input source"),
            Err(e) => e,
        };
        if razinux_platform::hid::current_user_id() == 0 {
            assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        } else {
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            assert!(
                error
                    .to_string()
                    .contains("Input node changed since selection"),
                "{error}"
            );
        }
    }
}
