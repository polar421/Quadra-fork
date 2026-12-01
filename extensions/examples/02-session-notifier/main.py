from quadra_sdk import Extension

quadra = Extension()


@quadra.on("roblox.running")
def running(payload):
    quadra.notify("Roblox is running", "Started the Roblox %s client." % payload["client"])


@quadra.on("roblox.closed")
def closed(payload):
    how = "It crashed." if payload["crashed"] else "It closed normally."
    quadra.notify("Roblox stopped", "%s Played for %s seconds." % (
        how, payload["seconds"]))


quadra.run()
