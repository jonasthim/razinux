# Linux foreground interface observations

Linked-application switching remains unfinished. This discovery records actual
Linux interfaces before selecting a provider or writing behavior fixtures. It
does not establish Razer profile-switching semantics.

The observed active local session is KDE Wayland. Installed KWin, Plasma and KDE
portal backend versions are6.8.4-1.1; xdg-desktop-portal is1.22.1-2.1. These are
package versions. Reading the KWin process executable returned EACCES; exact
running-binary identity is not established, and no privilege bypass was attempted.

Read-only introspection found:

- The inspected main KWin D-Bus interface exposes window-info methods, but no
  active-window identity property or activation event. No window-info method was
  called, and no KWin script was loaded.
- The public portal exposes Background.version2 with background-request/status
  operations. This is separate from the desktop backend contract.
- KDE's backend exposes `org.freedesktop.impl.portal.Background.GetAppState`
  and `RunningApplicationsChanged`. Its installed XML documents app-state
  values0background,1running and2foreground. Exposure alone does not establish a
  supported app-facing foreground feed.

One normal UID1000 caller made one `GetAppState` call with auto-start disabled.
The observed owner/UID and schema hashes remained consistent. The response was
`a{sv}`:13 string-key entries containing uint32 variants, with12running and1active.
Only a type/count projection was retained; app IDs, keys, titles, executable paths,
raw reply and raw-reply hashes were not printed or stored. This proves normal
snapshot read admission at that observation, not identity matching or tracking.

Foreground transitions, signal delivery, freshness, latency, lockscreen and
multisession behavior, identity uniqueness/coverage and other desktops remain
unmeasured. No subscription or focus change occurred. X11 EWMH/ICCCM headers,
Xwayland and socket metadata were present; no X11 connection or live property
read was attempted.

Private `linux-foreground-interface-discovery/session-1796887490876228046`
retains167 sealed files. The successful access probe retains7 files under
`linux-foreground-access-probe/session-1796888070077581328`. An earlier4-file
collector failure stopped before any data call because the installed binding
required a positional timeout argument; that harness correction did not bypass
access control or repeat the data probe. Root checked all three seals, the
installed schema and the retained projection. No product behavior, host policy,
input stream, user-window content or device setting changed.

## Selecting a window for a rule on KDE

On KWin Wayland 6.8.4, an ordinary session-bus caller invoked
`org.kde.KWin.queryWindowInfo` at `/KWin` on `org.kde.KWin`. The call took
no arguments. It waited for a click, then returned a dictionary. On Escape
it returned the named D-Bus error `org.kde.KWin.Error.UserCancel`.

| Selected window on the private display | Independent identity | Returned `resourceClass` | Returned `resourceName` |
| --- | --- | --- | --- |
| Native Wayland | `xdg_toplevel.set_app_id("org.razinux.PickerProbe")` | `org.razinux.PickerProbe` | `rzpick-probe` |
| XWayland | `WM_CLASS = "rzpick-X-instance", "RazinuxPickerXClass"` | `RazinuxPickerXClass` | `rzpick-X-instance` |

Disconnecting the caller left KWin waiting for input. A second query could
return `UserCancel` while the first selection was still active. The next click
was consumed by the outstanding selection. Escape also cleared it. A fresh
query then succeeded.

In the native Razinux GUI, Escape preserved the workspace. Selecting the
Wayland fixture opened an Application rule draft containing its class. Only
pressing Save advanced the stored generation from 1 to 2. Existing rules,
profiles and other workspace fields matched their original values. This
covers explicit rule creation. Applying profiles automatically as focus moves
still requires separate foreground tracking and device validation.
