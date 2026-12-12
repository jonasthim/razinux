// KWin scripting bridge. Razinux resolves and applies profile policy in Rust.
let active = null;
let lastClass = null;
let sequence = 0;
let disconnected = false;

function observe() {
    const currentClass = active ? active.resourceClass : "";
    const sample = currentClass === lastClass ? null : String(++sequence) + "\n" + currentClass;
    lastClass = currentClass;
    callDBus("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
             "NameHasOwner", "RAZINUX_OBSERVER_ADDRESS", function (present) {
        if (disconnected) {
            return;
        }
        if (!present) {
            disconnected = true;
            workspace.windowActivated.disconnect(activeChanged);
            if (active) {
                active.windowClassChanged.disconnect(observe);
            }
            callDBus("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting",
                     "unloadScript", "RAZINUX_OBSERVER_SCRIPT");
            return;
        }
        if (sample !== null) {
            callDBus("RAZINUX_OBSERVER_ADDRESS", "/org/razinux/Foreground",
                     "org.razinux.Foreground1", "Observe", sample);
        }
    });
}

function activeChanged() {
    if (active) {
        active.windowClassChanged.disconnect(observe);
    }
    active = workspace.activeWindow;
    if (active) {
        active.windowClassChanged.connect(observe);
    }
    observe();
}

workspace.windowActivated.connect(activeChanged);
activeChanged();
