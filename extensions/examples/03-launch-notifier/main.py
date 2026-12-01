from quadra_sdk import Extension

quadra = Extension()


@quadra.on("roblox.launch_started")
def started(payload):
    quadra.notify("Starting Roblox", "Quadra is launching the %s." % payload["client"])


@quadra.on("roblox.launch_failed")
def failed(payload):
    quadra.notify("Roblox didn't start", payload.get("error", "Unknown error"))


quadra.run()
