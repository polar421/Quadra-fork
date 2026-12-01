"""Package a Quadra extension folder into an installable zip.

    python3 extensions/tools/package.py extensions/examples/02-session-notifier

The SDK is copied next to the extension's entry point, so an installed package
never depends on files outside its own folder.
"""

import pathlib
import sys
import zipfile

SDK = pathlib.Path(__file__).resolve().parent.parent / "sdk" / "quadra_sdk.py"


def package(folder):
    folder = pathlib.Path(folder).resolve()
    manifest = folder / "manifest.toml"
    if not manifest.is_file():
        raise SystemExit("%s has no manifest.toml" % folder)
    target = folder.parent / (folder.name + ".zip")
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        for path in sorted(folder.rglob("*")):
            if path.is_file() and path != target:
                archive.write(path, path.relative_to(folder))
        archive.write(SDK, "quadra_sdk.py")
    return target


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    for folder in sys.argv[1:]:
        print(package(folder))
