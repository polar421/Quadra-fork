// Quadra overlay KWin integration.
// Keeps the main overlay maximized on its chosen output, keeps each pinned
// panel window above other applications, and binds the toggle shortcut.

const APP_ID = "org.quadrahq.QuadraOverlay";
const MAIN_APP_ID = "org.quadrahq.Quadra";
const PANEL_PREFIX = APP_ID + ".";
const NOTIFICATION_ID = APP_ID + ".notifications";
const SHORTCUT = "Ctrl+Alt+L";
const DISPLAY = "";

function targetScreen() {
    const screens = workspace.screens;
    if (DISPLAY && screens) {
        for (let index = 0; index < screens.length; index++) {
            if (screens[index].name === DISPLAY) {
                return screens[index];
            }
        }
    }
    const order = workspace.screenOrder;
    if (order && order.length > 0) {
        return order[0];
    }
    if (screens && screens.length > 0) {
        return screens[0];
    }
    return workspace.activeScreen;
}

function classOf(client) {
    return String(client.resourceClass || "");
}

function releaseMainWindow(client) {
    if (classOf(client) !== MAIN_APP_ID) {
        return false;
    }
    client.keepAbove = false;
    client.skipTaskbar = false;
    client.skipSwitcher = false;
    return true;
}

function panelId(client) {
    const resource = classOf(client);
    if (resource === NOTIFICATION_ID) {
        return "";
    }
    if (resource.indexOf(PANEL_PREFIX) === 0) {
        return resource.substring(PANEL_PREFIX.length);
    }
    return "";
}

function isNotification(client) {
    return classOf(client) === NOTIFICATION_ID;
}

function overlay() {
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {
        const client = windows[index];
        if (classOf(client) === APP_ID) {
            return windows[index];
        }
    }
    return null;
}

function reportPanel(panel, client) {
    if (!client) {
        return;
    }
    const actual = client.frameGeometry;
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        "PanelWindowState",
        panel,
        String(client.keepAbove),
        String(client.minimized),
        String(actual.x + "," + actual.y + " " + actual.width + "x" + actual.height)
    );
}

function applyPanel(client) {
    const panel = panelId(client);
    if (!panel) {
        return false;
    }
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {
        workspace.sendClientToScreen(client, screen);
    }
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
    if (client.maximized) {
        client.setMaximize(false, false);
    }
    reportPanel(panel, client);
    return true;
}

function applyNotification(client) {
    if (!isNotification(client)) {
        return false;
    }
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {
        workspace.sendClientToScreen(client, screen);
    }
    client.minimized = false;
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
    return true;
}

function pin(client) {
    if (!client || panelId(client) || isNotification(client)) {
        return;
    }
    if (classOf(client) !== APP_ID) {
        return;
    }
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {
        workspace.sendClientToScreen(client, screen);
    }
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {
        client.setMaximize(true, true);
    }
    raisePanels();
}

function raisePanels() {
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {
        if (panelId(windows[index]) || isNotification(windows[index])) {
            workspace.raiseWindow(windows[index]);
        }
    }
}

function notify(method) {
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        method
    );
}

function show() {
    const client = overlay();
    if (client) {
        client.minimized = false;
        pin(client);
        workspace.activeWindow = client;
        raisePanels();
    }
    notify("Show");
}

function hide() {
    notify("Hide");
}

function toggle() {
    const client = overlay();
    if (client && client.minimized) {
        show();
    } else {
        notify("Toggle");
    }
}

function apply(client) {
    if (releaseMainWindow(client)) {
        return;
    }
    if (!applyPanel(client) && !applyNotification(client)) {
        pin(client);
    }
}

workspace.windowList().forEach(apply);
workspace.windowAdded.connect(apply);
workspace.windowActivated.connect(apply);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
registerShortcut("QuadraOverlayShow", "Show Quadra overlay", "", show);
