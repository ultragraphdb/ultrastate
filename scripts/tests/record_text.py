# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""What the tests read from a record, without the binary they test: a hash, whether the record is
sealed, what it names, and the hash of a core. And `use_the_binary`, for scripts copied to a scratch
checkout, which cannot build the binary there.
"""
import hashlib
import os
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import receipt_binary  # noqa: E402

CHECKS = "conformance/refused/checks.txt"
GATE = "conformance/refused/gate.txt"
NAMED = re.compile(r"^- ([^`]+) `([^`]+)`: `([^`]+)`$", re.MULTILINE)
SEALED = re.compile(r"(?:\A|(?<=\n))Content: ([0-9a-f]{64})\n\Z")


def use_the_binary():
    """Names the workspace's binary, built if need be, in `ULTRASTATE_RECEIPTS`."""
    os.environ["ULTRASTATE_RECEIPTS"] = str(receipt_binary.binary())


def sha256(data):
    """The SHA-256 of the bytes or the text `data`, in hexadecimal."""
    return hashlib.sha256(data.encode("utf-8") if isinstance(data, str) else data).hexdigest()


def sha256_of(file):
    """The SHA-256 of the file."""
    return sha256(pathlib.Path(file).read_bytes())


def named(text):
    """What the record `text` names: each kind, name and value, in order."""
    return NAMED.findall(text)


def sealed(text):
    """Whether the last line of `text` holds the SHA-256 of the text above it."""
    match = SEALED.search(text)
    return bool(match) and match.group(1) == sha256(text[:match.start()])


def code_of(text):
    """The code of a generated file below its leading comment lines and the blank lines after."""
    lines = text.removesuffix("\n").split("\n")
    start = 0
    while start < len(lines) and (lines[start] in ("//", "#")
                                  or lines[start].startswith(("// ", "# "))):
        start += 1
    while start < len(lines) and lines[start] == "":
        start += 1
    return "\n".join(lines[start:]) + "\n"


def core_sha256(crate):
    """The SHA-256 of one line `<sha256>  <path>` for `Cargo.toml` and each file below `src/` and
    `tests/` of the crate in the folder `crate`, in the order of the paths, each hash that of the
    file's code."""
    files = [crate / "Cargo.toml"]
    for folder in ("src", "tests"):
        files += [file for file in (crate / folder).rglob("*") if file.is_file()]
    paths = sorted((file.relative_to(crate).as_posix(), file) for file in files)
    return sha256("".join(f"{sha256(code_of(file.read_text(encoding='utf-8')))}  {path}\n"
                          for path, file in paths))
