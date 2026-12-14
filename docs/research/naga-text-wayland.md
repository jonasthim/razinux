# Naga Pro Text Function on KDE Wayland

The [native Synapse evidence](naga-text-clipboard.md#recovered-native-path)
recovered clipboard output and four Control+V edges. The Wayland trials used
the same edge order to evaluate a Linux implementation. The saved assignment
format and its text limit come from the separate
[Synapse profile investigation](synapse4-profile-files.md#saved-text-assignments).

## Measured setup

The Linux desktop announced `ext_data_control_manager_v1` version 1 and
exposed Clipboard portal version 1. This inspection read protocol globals and
the interface version. The 34 clipboard and keyboard trials ran on a
private KWin 6.8.4 virtual compositor with a private session bus, input device
namespace and accessibility bus. A desktop clipboard manager was absent. A lab fixture accepted or denied the visible
portal dialog in that isolated session. The receive-side observations came
from native Qt 6.12.1 and GTK 3.24.52 text widgets.

The run pinned `kwin_wayland` SHA-256
`93a719f16454e814d2ac1bb1a0071ded5b7d43f3e7bf056c2572d44e6f160b07`
and `libkwin.so.6.8.4` SHA-256
`91c2d4d27d235589a11abe778ef536374dd7754a0d8a00299d143ff053d50d2f`.
The portal frontend 1.22.1 and KDE backend 6.8.4 were recorded separately
in the receipt.

## Clipboard portal ownership and delivery

The requested keyboard scope returned `devices=1`. When the session requested
clipboard access before starting, approval returned `clipboard_enabled=true`.
Denial retained the independently owned clipboard. A separate data-control
client supplied UTF-8 text, HTML and opaque bytes. The probe saved those
formats using `SelectionRead`, advertised the temporary text and sent the
four edges using the Remote Desktop portal's D-Bus input methods. The current
Rust macro player uses the separate EIS input interface.
[Clipboard portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Clipboard.html)
· [Remote Desktop portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html)

| Trial | Observation |
| --- | --- |
| Editor requests the temporary data | The portal sent a transfer serial. The probe wrote UTF-8 to the supplied descriptor, reported success and restored the snapshot while keeping the session open. The editor inserted the exact string once. Independent reads matched all three restored formats. |
| Independent client reads first | The same successful transfer arrived before the delayed editor asked for text. Restoring on that transfer made the editor paste the original text. |
| Independent client becomes the owner | Waiting for the change signal preserved the newer copy. In the control, an independent reader verified the newer copy while the portal client used its older ownership observation. The portal accepted the ensuing restore and replaced the newer copy. |
| Portal session closes while owning restored content | After close, an independent client found no available selection formats. |

The trace ties each transfer to a session, MIME type and serial. Those fields
give the clipboard owner enough information to write the bytes. They lack the
identity of the recipient, so transfer completion alone cannot distinguish the
editor's paste from another reader.

## KWin conditional restore

KWin implements conditional restoration for a data-control offer carrying the
`application/x-kde-onlyReplaceEmpty` MIME marker. The mechanism distinguishes
a disconnected native Wayland selection owner from a live client clearing its
selection. The lab tests used the installed compositor with independent
clients for the selection and its observation.
[KWin conditional-restore change](https://github.com/KDE/kwin/commit/d9de57d2bda68e6964a904ca7454946515de5435)
· [ext-data-control protocol](https://wayland.app/protocols/ext-data-control-v1)

| State before the restore request | Result on KWin 6.8.4 |
| --- | --- |
| The native Wayland clipboard owner's connection exited | KWin accepted the marked offer. Independent reads matched the three supplied formats. |
| The native owner cleared the clipboard while staying connected | KWin refused the marked offer. The clipboard stayed empty. |
| A newer copy still had a live owner | KWin refused the marked offer. The newer bytes remained available. |
| The Remote Desktop clipboard session closed | KWin refused the marked offer after the portal-owned selection became empty. |

A second path granted keyboard input through the portal and kept ownership
outside that session. An independent native Wayland client served the
temporary clipboard, then disconnected. A different client restored the
saved formats through the marker after the keyboard session ended. In the
delayed editor trial the exact Unicode text was inserted and all three
original formats were available after the portal closed. A later owner
prevented restoration. When an unrelated reader deliberately requested the
temporary data first, restoring on its transfer still made the editor paste
the old clipboard.

The KWin marker can preserve a newer owner and restore after a native owner
exits. Recipient correlation is still required before initiating restoration.
The production Wayland path remains unmapped, and physical mouse activation
was outside the lab.

The lab receipt SHA-256 is `41032bf50126dc1ab4ea40006a495ed6db75f4aa78a86788e235277c017d36d5`.
