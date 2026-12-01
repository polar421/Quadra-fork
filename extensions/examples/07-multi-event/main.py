from quadra_sdk import Extension

quadra = Extension()


def recorder(event):
    def handle(payload):
        quadra.log("%s %s" % (event, payload))
    return handle


for hook in (
    "app.ready",
    "config.saved",
    "roblox.launch_started",
    "roblox.running",
    "roblox.closed",
    "roblox.version_changed",
    "graphics.renderer_changed",
    "vr.mode_changed",
    "app.shutdown",
):
    quadra.on(hook, recorder(hook))


quadra.run()
