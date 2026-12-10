#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Add the copyright header to source files, or check that every file has it.

    scripts/license-headers.py           # add it where it is missing, and
                                         # rewrite a previous holder's
    scripts/license-headers.py --check   # list files without it, or with a
                                         # previous holder's; exit 1 if any

Covers the Rust and Lean sources under crates/ and bench/ and the scripts
under scripts/, tracked or not yet tracked (ignored files are skipped). A
header line that names a previous holder of this repository's code
(`PREVIOUS`) is rewritten in place, in whatever comment it stands; a file
that names any other copyright holder in its first lines is left alone.
"""
import pathlib
import subprocess
import sys

LINES = [
    "Copyright (c) 2026. Marvin Hansen. All Rights Reserved.",
    "",
    'Licensed under the Apache License, Version 2.0 (the "License").',
    "SPDX-License-Identifier: Apache-2.0",
]
# Holders the code had before it came to this repository: their header line
# is rewritten to LINES[0].
PREVIOUS = [
    "Copyright 2026 Carver Automation Corporation.",
    "Copyright 2026 Marvin Hansen",
]
COMMENT = {".rs": "//", ".sh": "#", ".py": "#", ".lean": "--"}
ROOTS = ("crates", "bench", "scripts")
HEAD = 8  # lines in which a header is looked for


def header(suffix: str) -> str:
    mark = COMMENT[suffix]
    return "".join(f"{mark} {line}".rstrip() + "\n" for line in LINES)


def files() -> list[pathlib.Path]:
    try:
        out = subprocess.run(
            ["git", "ls-files", "--cached", "--others", "--exclude-standard", *ROOTS],
            check=True, capture_output=True, text=True,
        ).stdout
        found = map(pathlib.Path, out.split("\n"))
        return sorted(p for p in found if p.suffix in COMMENT and p.is_file())
    except (FileNotFoundError, subprocess.CalledProcessError):
        return [
            p
            for root in ROOTS
            for p in sorted(pathlib.Path(root).rglob("*"))
            if p.is_file() and p.suffix in COMMENT and not p.name.startswith("._")
        ]


def rewrite_previous(text: str) -> str | None:
    """The text with a previous holder's header line rewritten, or None."""
    lines = text.split("\n")
    for i, line in enumerate(lines[:HEAD]):
        for old in PREVIOUS:
            if old in line:
                lines[i] = line.replace(old, LINES[0])
                return "\n".join(lines)
    return None


def with_header(path: pathlib.Path, text: str) -> str:
    # A shebang stays on the first line.
    first, rest = "", text
    if text.startswith("#!/"):
        first, _, rest = text.partition("\n")
        first += "\n"
    return first + header(path.suffix) + "\n" + rest.lstrip("\n")


def main() -> int:
    check = "--check" in sys.argv[1:]
    missing, previous = [], []
    for path in files():
        text = path.read_text()
        rewritten = rewrite_previous(text)
        if rewritten is not None:
            previous.append(path)
            if not check:
                path.write_text(rewritten)
            continue
        if "Copyright" in "\n".join(text.split("\n")[:HEAD]):
            continue
        missing.append(path)
        if not check:
            path.write_text(with_header(path, text))
    if check:
        for path in missing:
            print(f"no header: {path}")
        for path in previous:
            print(f"previous holder: {path}")
        return 1 if missing or previous else 0
    print(f"added the header to {len(missing)} file(s); "
          f"rewrote a previous holder's in {len(previous)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
