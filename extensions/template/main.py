from quadra_sdk import Extension

quadra = Extension()


@quadra.on("app.ready")
def ready(payload):
    info = quadra.request("app.info")
    quadra.log("%s is ready on Quadra %s" % (
        quadra.hello.get("extension_id", "extension"), info["quadra_version"]))


quadra.run()
