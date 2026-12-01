"""Quadra extension SDK.

Extensions are separate processes that speak JSON lines over standard input and
standard output. This module wraps that protocol, so an extension only needs to
import it, register handlers and call ``run``.

    from quadra_sdk import Extension

    quadra = Extension()

    @quadra.on("app.ready")
    def ready(payload):
        quadra.log("Hello from " + quadra.hello["extension_id"])

    quadra.run()
"""

import json
import sys


class QuadraError(Exception):
    """A request Quadra refused or couldn't answer."""

    def __init__(self, message, code="error"):
        super().__init__(message)
        self.code = code


class Extension:
    """One extension process talking to Quadra."""

    def __init__(self):
        self.hello = {}
        self.permissions = []
        self.settings = {}
        self._handlers = {}
        self._next_id = 1

    def on(self, event, handler=None):
        """Register a handler for one hook, for example ``roblox.running``."""
        def register(function):
            self._handlers.setdefault(event, []).append(function)
            return function

        if handler is None:
            return register
        return register(handler)

    def log(self, message, level="info"):
        self._write({"type": "log", "level": level, "message": str(message)})

    def notify(self, title, body):
        self._write({"type": "notify", "title": str(title), "body": str(body)})

    def ui(self, rows):
        self._write({"type": "ui", "rows": rows})

    def setting(self, key, fallback=""):
        return self.settings.get(key, fallback)

    def request(self, method, **params):
        request_id = self._next_id
        self._next_id += 1
        self._write(
            {"type": "request", "id": request_id, "method": method, "params": params}
        )
        while True:
            message = self._read()
            if message is None:
                raise QuadraError("Quadra closed the connection.")
            if message.get("type") == "shutdown":
                raise QuadraError("Quadra is shutting down.")
            if message.get("type") == "response" and message.get("id") == request_id:
                if message.get("ok"):
                    return message.get("result")
                error = message.get("error") or {}
                raise QuadraError(
                    error.get("message", "Quadra refused the request."),
                    error.get("code", "error"),
                )
            self._handle(message)

    def run(self):
        self._write({"type": "ready"})
        while True:
            message = self._read()
            if message is None or message.get("type") == "shutdown":
                return
            self._handle(message)

    def _handle(self, message):
        kind = message.get("type")
        if kind == "hello":
            self.hello = message
            self.permissions = message.get("permissions", [])
            self.settings = message.get("settings", {})
            return
        if kind == "event":
            for handler in self._handlers.get(message.get("name"), []):
                handler(message.get("payload") or {})
            return

    def _write(self, message):
        sys.stdout.write(json.dumps(message) + "\n")
        sys.stdout.flush()

    def _read(self):
        line = sys.stdin.readline()
        if not line:
            return None
        try:
            return json.loads(line)
        except ValueError as error:
            raise QuadraError("Quadra sent a message that isn't JSON: %s" % error)


def main(extension):
    try:
        extension.run()
    except QuadraError as error:
        extension.log(str(error), "error")
        raise SystemExit(1)
