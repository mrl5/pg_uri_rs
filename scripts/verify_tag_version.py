import os
import sys
import tomllib

with open("Cargo.toml", "rb") as manifest:
    version = tomllib.load(manifest)["package"]["version"]
expected = f"v{version}"
actual = os.environ["RELEASE_TAG"]
if actual != expected:
    print(f"Tag {actual!r} does not match package version: expected {expected!r}", file=sys.stderr)
    sys.exit(1)
print(f"Tag matches package version: {expected}")
