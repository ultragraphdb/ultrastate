# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The folders of a specification, from the one file `config.path` that names them.

The file holds one line `<name> = <path>` for each of `spec`, `config`, `lib`, `paper` and `out`,
each path from the file's own folder; blank lines and lines that start with `#` are skipped.
`ultrastate_tla::SpecPaths` reads the same file in Rust.
"""
import pathlib

FILE = "config.path"
NAMES = ("spec", "config", "lib", "paper", "out")


def read(folder):
    """The folders the file in `folder` names, by name; ValueError when a line is not
    `<name> = <path>`, or a name is unknown, given twice or missing."""
    file = pathlib.Path(folder) / FILE
    found = {}
    for line in map(str.strip, file.read_text(encoding="utf-8").splitlines()):
        if not line or line.startswith("#"):
            continue
        name, _, path = (part.strip() for part in line.partition("="))
        if not path:
            raise ValueError(f"{file}: `{line}` is not `<name> = <path>`")
        if name not in NAMES:
            raise ValueError(f"{file}: `{name}` is none of {', '.join(NAMES)}")
        if name in found:
            raise ValueError(f"{file}: `{name}` is given twice")
        found[name] = file.parent / path
    for name in NAMES:
        if name not in found:
            raise ValueError(f"{file}: `{name}` is missing")
    return found


def find(path):
    """The folders the nearest file at or above `path` names; None without such a file."""
    path = pathlib.Path(path).resolve()
    for folder in (path, *path.parents):
        if (folder / FILE).is_file():
            return read(folder)
    return None
