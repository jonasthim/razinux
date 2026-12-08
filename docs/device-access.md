# Linux device access

`devices` and `hid-devices` enumerate kernel metadata without opening the control interface. `naga-status` opens the selected Naga Pro USB control interface and sends query requests for firmware, device mode, DPI class 0, global polling and polling profile 1. It does not expose setting writes, pairing or firmware updates. These protocol selectors are reported explicitly; their software/onboard roles are still being compared with the reference.

Linux initially returned `Permission denied` for this workstation's `/dev/hidraw1`. The packaged udev rule grants the active local seat user access to USB Razer HID interfaces through `uaccess`. It does not change group membership or grant access to other vendors. The application remains an ordinary user process.

To install the rule from the repository root:

```sh
sudo install -m 0644 packaging/70-razinux.rules /etc/udev/rules.d/70-razinux.rules
sudo udevadm control --reload
sudo udevadm trigger --action=change --subsystem-match=hidraw --property-match=ID_VENDOR_ID=1532
sudo udevadm settle
cargo run -p razinux -- hid-devices
cargo run -p razinux -- naga-status
```

Inspect an existing `/etc/udev/rules.d/70-razinux.rules` before replacing it. The rule must sort before the system's seat-late access rule. A graphical session managed by logind is required for `uaccess`; headless service access needs a separate installation policy.

With multiple Naga interfaces, select the exact path reported by `hid-devices`:

```sh
cargo run -p razinux -- naga-status --device /dev/hidraw1
```

The diagnostic owns a per-interface advisory lock in the current user's private runtime directory and revalidates the device-node/sysfs generation. Disconnect, replacement, stale replies or I/O errors invalidate the session. Ten busy-response reads are allowed with 30 ms spacing; an OUT command is not blindly resent. Individual feature-report ioctl duration is controlled by the kernel, so this is not an overall cancellable deadline.

To remove the access rule, remove only the installed Razinux rule, reload udev rules, and reconnect the affected device or refresh its access through the seat manager. Verify the resulting device ACL; deleting a rule alone does not immediately revoke an already granted ACL.

Protocol fixtures and a successful query do not establish complete Naga support. Record the actual firmware/transport and compare each operation against the pinned Windows reference before marking that operation physically verified.
