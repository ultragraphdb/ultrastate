# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The binary `ultrastate_receipts`, which compares and writes the receipts and proof records.

    run(arguments, root, text=None)    runs it on the checkout `root`, `text` on its standard input
    output(arguments, root, text=None) what that run prints; ValueError when it fails
    seal(file, text)                   writes `text` with the line of its own hash to `file`

The binary is `ULTRASTATE_RECEIPTS` when set, else the workspace's debug build, which the first
call builds.
"""
import functools
import os
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent.parent
NAME = "ultrastate_receipts"


@functools.cache
def binary():
    """The path of the binary; builds it unless `ULTRASTATE_RECEIPTS` names one."""
    if given := os.environ.get("ULTRASTATE_RECEIPTS"):
        return pathlib.Path(given)
    subprocess.run(["cargo", "build", "--quiet", "--manifest-path", ROOT / "Cargo.toml", "-p", NAME],
                   check=True)
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    return target.resolve() / "debug" / NAME


def run(arguments, root, text=None, capture=False):
    """Runs the binary with `arguments` on the checkout `root`, `text` on its standard input, and
    returns the completed process; its output is captured when `capture`, else printed."""
    return subprocess.run([binary(), *arguments, "--root", pathlib.Path(root)], input=text,
                          text=True, capture_output=capture, check=False)


def output(arguments, root, text=None):
    """What the binary prints when run with `arguments` on the checkout `root`, `text` on its
    standard input; ValueError with its message when it fails."""
    done = run(arguments, root, text, capture=True)
    if done.returncode != 0:
        raise ValueError(done.stderr.strip().removeprefix(f"{NAME}: "))
    return done.stdout


def seal(file, text):
    """Writes `text`, which ends in a line break, with the line of its own hash to `file`, whole or
    not at all; ValueError when it cannot."""
    output(["seal", pathlib.Path(file)], ROOT, text)
