#!/usr/bin/env python3

import os
import sys

from package_version import package_version

expected = f"v{package_version()}"
actual = os.environ["RELEASE_TAG"]
if actual != expected:
    print(f"Tag {actual!r} does not match package version: expected {expected!r}", file=sys.stderr)
    sys.exit(1)
print(f"Tag matches package version: {expected}")
