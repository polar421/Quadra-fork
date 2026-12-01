from quadra_sdk import Extension

quadra = Extension()


@quadra.on("app.ready")
def ready(payload):
    keys = quadra.request("config.list")["keys"]
    renderer = quadra.request("config.get", key="renderer")["value"]
    quadra.log("readable keys: %s" % ", ".join(keys))
    quadra.log("renderer is %s" % renderer)
    name = quadra.request("settings.get", key="greeting_name")["value"]
    quadra.log("greeting %s" % (name or quadra.setting("greeting_name", "Player")))
    quadra.request("settings.set", key="greeting_name", value="Player")


quadra.run()
