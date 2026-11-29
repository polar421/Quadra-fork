// Quadra overlay KWin integration.
// Keeps the overlay above Roblox and binds the toggle shortcut.
//
// Quadra's Settings panel writes this file with the shortcut you choose and
// copies it to ~/.local/share/kwin/scripts/quadra-overlay/contents/code/main.js.
// Enable "Quadra Overlay" under System Settings → KWin Scripts.

const CAPTION = "Quadra Overlay";
const SHORTCUT = "Ctrl+Alt+L";

function pin(client) {
    if (!client || client.caption !== CAPTION) {
        return;
    }
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {
        client.setMaximize(true, true);
    }
}

function toggle() {
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        "Toggle"
    );
}

workspace.windowList().forEach(pin);
workspace.windowAdded.connect(pin);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
