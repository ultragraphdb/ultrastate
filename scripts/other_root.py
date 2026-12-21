# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""What the scripts that take `--root` share: where they look below a root, and whether another
repository checks with the tools and refuses the errors of this checkout.

    searched(root, own)                 the folder below which specifications lie
    files(folder, name)                 the files below `folder` whose name matches the pattern
    differences(root, own, lists, tools) one sentence for each list or pin that differs

`own` is the root of the UltraState checkout the scripts run from.
"""
import fnmatch
import os
import pathlib

import receipt_binary


def searched(root, own):
    """The folder of `root` that holds specifications: `examples` in UltraState, else the root."""
    return root / "examples" if root == own else root


def files(folder, name):
    """Every file below `folder` whose name matches the pattern `name`, sorted, outside the folders
    named `target` and those whose name starts with a dot."""
    found = []
    for place, inner, names in os.walk(folder):
        inner[:] = [entry for entry in inner if entry != "target" and not entry.startswith(".")]
        found += [pathlib.Path(place) / file for file in fnmatch.filter(names, name)]
    return sorted(found)


def differences(root, own, lists, tools):
    """One sentence for each of `lists`, paths from the root, whose bytes at `root` are not those at
    `own`, and for each of `tools` that the two pin differently or `root` does not pin; none for
    `own` itself."""
    if root == own:
        return []
    out = []
    for name in lists:
        file = root / name
        if not file.is_file():
            out.append(f"{root} has no {name}; copy it from {own}")
        elif file.read_bytes() != (own / name).read_bytes():
            out.append(f"{name} in {root} differs from the one in {own}")
    for tool in tools:
        try:
            pinned = receipt_binary.output(["pins", tool], root)
        except ValueError as error:
            out.append(f"{root}: {error}")
            continue
        wanted = receipt_binary.output(["pins", tool], own)
        if pinned != wanted:
            out.append(f"{root} pins {pinned.strip()}, {own} pins {wanted.strip()}")
    return out
