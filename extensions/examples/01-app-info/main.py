from quadra_sdk import Extension

quadra = Extension()


@quadra.on("app.ready")
def ready(payload):
    info = quadra.request("app.info")
    quadra.log("Quadra %s on %s, API %s" % (
        info["quadra_version"], info["platform"], info["api_version"]))


quadra.run()
