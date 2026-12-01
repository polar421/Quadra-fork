from quadra_sdk import Extension

quadra = Extension()


@quadra.on("app.ready")
def ready(payload):
    status = quadra.request("roblox.status")
    rows = [
        {"label": "Roblox Player", "value": status["player_version"] or "not installed"},
        {"label": "Roblox Studio", "value": status["studio_version"] or "not installed"},
        {"label": "Running", "value": status["running_client"] if status["running"] else "nothing"},
    ]
    quadra.ui(rows)


quadra.run()
