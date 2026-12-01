# Quadra extension examples

Each folder is a complete extension: a `manifest.toml` and the program it starts.
They use the SDK in `../sdk/quadra_sdk.py`.

Package one with:

    python3 extensions/tools/package.py extensions/examples/02-session-notifier

Then install the zip from Quadra's Settings → Extensions tab, review the
permissions it asks for and enable it. For a folder install, copy
`extensions/sdk/quadra_sdk.py` into the extension folder first, because only the
extension's own folder is copied when it is installed.
