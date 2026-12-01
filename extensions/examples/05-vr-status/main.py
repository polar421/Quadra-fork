from quadra_sdk import Extension

quadra = Extension()


def summarize():
    status = quadra.request("vr.status")
    runtime = status["runtime"] or "no runtime detected"
    quadra.notify("VR status", "VR %s, runtime: %s" % (
        "on" if status["enabled"] else "off", runtime))


@quadra.on("app.ready")
def ready(payload):
    summarize()


@quadra.on("vr.mode_changed")
def changed(payload):
    summarize()


quadra.run()
