# Linux foreground interface observations

These observations cover the Linux interfaces used to resolve linked application
profiles. Automatic device application remains pending. Synapse behavior is
tracked in [Synapse profile switching](synapse-profile-switching.md).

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

## Foreground state and the class stored in a rule

A private KWin Wayland 6.8.4 session moved focus between two native Qt
windows, then between a native window and an XWayland window. The KDE portal
backend's `GetAppState` returned state 2 for the focused fixture and state 1
for the other. Two consecutive `RunningApplicationsChanged` signals arrived
on each of the two measured native focus changes, so a signal count does
not identify a particular transition.

| Focused fixture | KWin window class | Foreground key returned by KDE’s portal backend |
| --- | --- | --- |
| Native Wayland fixture | `org.razinux.FocusAlpha` | `org.razinux.FocusAlpha` |
| XWayland fixture with no desktop file | `RazinuxPickerXClass` | `RazinuxPickerXClass` |
| Same XWayland class with an explicit desktop entry | `RazinuxPickerXClass` | `org.razinux.DifferentDesktopEntry` |

For the last row, X11 `WM_CLASS`, the `_KDE_NET_WM_DESKTOP_FILE` property,
KWin's own window dictionary and the foreground snapshot were all recorded
in the same session. Matching a saved window class against that snapshot
alone would miss this application. These measurements cover the private KDE
backend with synthetic windows. The picker fills the class supplied by KWin. Automatic rule activation remains open.

The private evidence records are `kwin-private-app-switch-current`,
`kwin-private-mixed-app-switch-current` and
`kwin-private-desktop-id-switch-current`. The latter two capture digests are
`fa2c89e44f838f190350d20782eaca22cf6193729597f6201cb2e736c9757aae` and
`69a67da4bea94fa4e7f9b8b008c5188730bcc02bfa16e4d1274ac6c04456c792`.

## Observing the rule’s class in KWin

A private KWin Wayland 6.8.4 session loaded a short script using KWin’s
scripting API. The script reported `workspace.activeWindow.resourceClass`
at startup and after `workspace.windowActivated`. It also watched
`windowClassChanged` on the active window. The receiver got only the class
string. Its recorded D-Bus sender matched KWin’s unique name across the run.

| Action in the private session | Class received |
| --- | --- |
| Start the script while the native fixture has focus | `org.razinux.FocusAlpha` |
| Focus the XWayland fixture with a different desktop entry ID | `RazinuxPickerXClass` |
| Change the focused XWayland fixture’s `WM_CLASS` using Xlib | `RazinuxPickerRenamedClass` |
| Close the XWayland fixture and return focus to the native fixture | `org.razinux.FocusAlpha` |
| Close the remaining fixture | Empty string |

KWin’s window dictionary independently returned the renamed class. Focus
remained on the same window during the change. The script unloaded at the
end of the run. The empty event represents a live observation of no active
window in this test.

A second run stopped the receiver while a native window had focus, then
started a fresh receiver under the same bus name. No snapshot arrived during
the next 900 ms. Reloading the test script returned the original class
immediately. A subsequent change to the XWayland window delivered its class
once. A listener that reconnects therefore needs an explicit initial
observation from this style of event source. The private
`kwin-private-class-reconnect-current` result has SHA-256
`d2f89090813cc139d9cd593841ba922d6cc1b67b8502cedd8af00ecb335884ab`.

The private capture `kwin-private-class-observer-current` includes the
reproduction harness, script, D-Bus sequence and window metadata. The
result SHA-256 is `4ddffacf69c3b8218182b5e2dbd9be62aca851a4c6daed1767a33dc89fd1cc0d`.
The tested KWin executable SHA-256 is
`93a719f16454e814d2ac1bb1a0071ded5b7d43f3e7bf056c2572d44e6f160b07`.
The experiment used a disposable desktop and synthetic windows. The
packaged app currently uses KWin for explicit rule creation. [KWin scripting
API](https://develop.kde.org/docs/plasma/kwin/api/) · [Synapse profile switching](synapse-profile-switching.md)

## Razinux foreground observer

The Rust observer loads a temporary script through the confirmed KWin
D-Bus owner. The script sends only a sequence number and the exact window
class to the observer's unique bus address. The Rust receiver checks the
sender and discards older sequence numbers. Each snapshot also checks that
the original compositor still owns the service name. The initial desktop
implementation started the observer while its window was open, app switching
was enabled, and at least one application rule was enabled. It unloaded the
script when the user disabled observation or closed the app. If the private
receiver disappears abruptly, the script unloads itself at the next focus or
active class event.

On a private KWin Wayland 6.8.4 display, the Rust observer received the native
fixture's class at startup. Focusing the XWayland fixture selected the
profile for its window class, even though its desktop entry had a different
ID. Renaming that window's class without changing focus restored the
configured fallback. Restarting the observer returned a fresh initial
snapshot. Closing the remaining fixtures produced an empty observation,
which selected the fallback directly. The original workspace generation
and SQLite bytes were identical after the run. A separate caller using the
private bus received AccessDenied when it tried to submit an observation.
After a forced observer bus disconnect, the next focus event removed the
abandoned script from KWin.

The opted-in test is
`kwin_foreground::tests::private_kwin_observations_resolve_rules_and_restart_with_a_snapshot`.
The private harness is in `kwin-foreground-loss-current`. It isolates the
display, bus, process namespace and fixture workspace. The test binary
SHA-256 was
`654e34209a54af1581c9ae97f18866bfb292034ab784d36583ecdb16aa515f24`
and its passing log SHA-256 was
`d59ceb11a4e5e90ed412511980921ccbc58aa29cbf7f224992262d096a121d2d`.
In a second private KWin Wayland 6.8.4 run, clicking the native Settings
toggle committed the preference. The App switching screen showed the
Desktop fallback while Razinux was focused and Shooter while the linked
Qt fixture was focused. SQLite generations advanced only for the three
explicit preference edits. A private D-Bus query confirmed the script
unloaded both when the preference was disabled and on normal GUI exit.
The `kwin-gui-foreground-current` acceptance record has SHA-256
`3e108f17e62cec53c33e74160e60fe9601e5d877b8e2da02f6bf65c1db029894`.
The desktop preview has no device application path.

## X11 foreground observation

A disposable Xvfb display ran Fluxbox, executable SHA-256
`d53bd0cc55b5aff8cb685172876a081f6a2be781b95e7206b9c2fde7a24edfe6`.
The root window and the window manager's supporting window agreed on
`_NET_SUPPORTING_WM_CHECK`. The root `_NET_ACTIVE_WINDOW` property was
absent before Fluxbox started. With Fluxbox running, it held the focused
window ID as `WINDOW/32` and reported zero after both fixtures closed.
Each fixture's `WM_CLASS` held two null-terminated strings. Changing the
application class while focus stayed on the same window updated the property.
The accented character in the test class arrived as the Latin-1 byte
`e9`. [EWMH window properties](https://specifications.freedesktop.org/wm/latest/ar01s03.html) · [ICCCM window class](https://xorg.freedesktop.org/archive/current/doc/xorg-docs/icccm/icccm.html#wm_class_property)

On X11 the Rust observer reads the EWMH active window and the application
class in `WM_CLASS`. It checks the active window again after reading its
class and checks that the original window manager still owns the supporting
window. It retries when the provider becomes unavailable. On KDE Wayland
the observer still receives the class through KWin.

In the native GUI on the private X11 display, enabling app switching showed
the Desktop fallback. Focusing the two fixture windows selected Editor and
Shooter in turn. Changing the focused window's class to
`RazinuxFocusRénamed` selected Editor with the same window ID. Focusing
Razinux again restored Desktop. The workspace generation advanced from
1 to 2 on enable and from 2 to 3 on disable. The stored document and generation
were identical throughout the focus transitions. The test masked hardware
access and stopped its private resident at the end.

The private evidence is in `x11-foreground-current`. The raw property
observation SHA-256 is
`c5981110e83874202ff5d2322d81406b3c7f7d612537f330d93ac239cfe0ca5e`.
The native GUI acceptance record SHA-256 is
`fda9e51cf41976aeb2fdfff3e9a6e749994b4177c8941bff22b33e61b1241591`.

### Picking a window on X11

On the same private Fluxbox display, the installed `xprop` interacted with
two fixture windows. Clicking the first window's contents returned its class.
Clicking the second window's title bar returned its client class, including
the accented letter. Requesting the frame property explicitly returned no
class. The managed client had ICCCM `WM_STATE`. Its frame did not.

A second probe opened its own X11 connection. With the pointer grabbed at
the root, a primary press and release on a title bar named the enclosing
frame and carried root coordinates. With the keyboard grabbed, the server
delivered the mapped Escape press and release to the selector. A competing
connection could acquire both grabs after the original connection closed.
The private event observation SHA-256 is
`dd7e28e389cc8683c6d0ff639f44676e448d47e43b3b266254dc11ce14c37514`.
[X11 input events and grabbing](https://xorg.freedesktop.org/releases/current/doc/xproto/x11protocol.html)

In the native GUI, **Pick a window** starts one selection on its own X11
connection. The picker follows the click into client content. On a
decoration it accepts the enclosing frame only when that frame contains
one managed client in the window manager's EWMH client list. Escape
cancels the selection. The app closes the selection connection when
leaving the page or closing the window.

The private native GUI selected a window by its contents and opened a
rule draft. Cancelling preserved the original workspace. Picking the
second window by its title bar and pressing **Save** wrote the exact
class `PrivatePickérB` and advanced the generation from 1 to 2. Escape
cancelled an active selection and released input. Closing the GUI while
another selection was active also released both input grabs. The test
masked hardware access. The GUI acceptance receipt SHA-256 is
`91f1fccdc5157a92512eb66eb2b31f2041d0046348a7049d349cff5f4b93f273`.

## Foreground profile resolution in the resident

Run `razinux service focused-profile` from the same user session as the
resident. The command prints a JSON state and, when resolution succeeds, the
selected saved profile ID. Resolving profile rules requires **App switching**
and at least one enabled rule. The resident also uses the same desktop
observer for [Naga V2 Pro browsing decisions](naga-v2-pro-wheel.md#resident-browsing-decision)
when the active profile has an enabled Linux class list. Both consumers
use the X11 and KDE Wayland providers described above.

`disabled` and `no_enabled_rules` report the saved configuration. `waiting`
means that a current selection is pending. `unavailable` means that the
resident cannot observe or resolve focus. In `resolved` state, a null
`profile` means that the workspace has no matching rule, fallback, or active
profile. The command does not return window titles or classes.

The service uses the same rule order and fallback as the desktop preview.
Resolution leaves the saved profile and workspace generation intact. Applying
the selected settings to physical devices is a separate, pending feature.

A source-built CLI was tested with devices disabled and no Razinux window.
The private Xvfb/Fluxbox run resolved two focused windows, picked up a class
change on the same window, cleared the selection when Fluxbox stopped, and
recovered after Fluxbox restarted. Before the first window opened, Fluxbox
had not set the active-window property and the resident reported
`unavailable`. After the test windows closed, the zero-valued property
selected the fallback. The private KWin Wayland run selected profiles for
both native Wayland and XWayland windows, picked up a class change, and
selected the fallback after both windows closed. In both tests, the saved
document and generation stayed identical through the focus changes.

Private acceptance records in `resident-foreground-selection-current`

- Native CLI SHA-256 `c30e1d62c6737c3fad9a9531d5a0cd9783152b2401cf8cf10b372c6d620d63b1`
- X11 receipt SHA-256 `e9e451b0495589c739afffb2027c98b07a9529199cfb1fed718f298f96982e94`
- KWin receipt SHA-256 `f9f483a583fea447495da51e221ab31dbe0c05472ba0222b8d6bb8b79fffd274`

### App switching page

The App switching page reads the resident's selection for the workspace
generation displayed in the window. If another client saved a newer
workspace, the page asks the user to reopen it. The desktop no longer starts
a second foreground observer. It polls the resident only while the App
switching tab is open with at least one enabled rule. Closing the window
keeps the resident observing when the saved preference is enabled.

The source-built desktop and CLI agreed on the selection in isolated
Xvfb/Fluxbox and KWin Wayland sessions. The X11 run exercised changes to
the focused class and a window manager restart. The Wayland run observed a
single KWin script for each enabled interval and verified that it unloaded
after disabling app switching or stopping the resident. In both tests the
resident kept resolving profiles after the window closed. Only explicit
preference changes advanced the workspace generation. Hardware was masked.

Private acceptance records in `desktop-resident-foreground-current`

- X11 receipt SHA-256 `1beb5d8fab5821516439588935bdc6f0c66b316da9c3119a4e5f6bcfc5abf684`
- KWin receipt SHA-256 `f3bff2f2f275aec0a643a0687f5311b5d5816f15aa33cd857325af08fc7028d5`
