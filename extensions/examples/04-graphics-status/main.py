from quadra_sdk import Extension

quadra = Extension()


def report(payload):
    status = quadra.request("graphics.status")
    quadra.log("renderer=%s vulkan=%s opengl=%s zink=%s" % (
        status["renderer"], status["vulkan"], status["opengl"], status["zink"]))


@quadra.on("app.ready")
def ready(payload):
    report(payload)


@quadra.on("graphics.renderer_changed")
def changed(payload):
    quadra.log("renderer changed to %s" % payload["renderer"])


quadra.run()
