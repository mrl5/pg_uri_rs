#!/usr/bin/env python3

import tomllib


def package_version():
    with open("Cargo.toml", "rb") as manifest:
        return tomllib.load(manifest)["package"]["version"]


if __name__ == "__main__":
    print(package_version())
