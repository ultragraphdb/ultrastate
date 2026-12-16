#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Write or verify the receipt of an example at bounds larger than its committed crates'.

    ULTRASTATE_GENERATOR=target/release/gen scripts/larger-receipt.py \\
        examples/paxos/paxos_single paxos_single_larger \\
        MCSynodClusterLarger.cfg MCSynodClusterLargerBuggy.cfg [--threads=N] [--verify]

A generated core holds its model's constants, so larger bounds take crates of their own. The
script generates them from the configuration of the example's `spec/`, and the bug control from
the second configuration, into the example's folder `.larger/`, which git ignores. It builds them
there as a workspace with the repository's dependencies, lints, profile and lock file, then runs
the check binary's mode `receipt`, which writes `out/<name>.receipt.md`, or with `--verify`
fails unless the committed one agrees.

Exits with the status of the first step that fails.
"""
import argparse
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CAP_MB = 8000
SECONDS = 9000


def manifest(root, names):
    """The repository's manifest `root` with the crates `names` and their check crates as the
    members, and each dependency given by a path found from any folder."""
    members = ", ".join(f'"{name}", "{name}_check"' for name in names)
    text, replaced = re.subn(r"members = \[.*?\]", f"members = [{members}]", root, count=1,
                             flags=re.DOTALL)
    if replaced != 1:
        raise ValueError("the repository's Cargo.toml lists no members")
    return re.sub(r'path = "(crates/[^"]+)"', lambda m: f'path = "{ROOT / m[1]}"', text)


def step(command, **options):
    """Runs `command`, and ends the script with its status if it fails."""
    status = subprocess.run([str(part) for part in command], check=False, **options).returncode
    if status != 0:
        sys.exit(status)


def main():
    parser = argparse.ArgumentParser(description="The receipt of an example at larger bounds.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate and of its receipt")
    parser.add_argument("config", help="the larger model's configuration, in the example's spec/")
    parser.add_argument("control", help="the same model with the deliberate bug")
    parser.add_argument("--threads", type=int)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    if not generator:
        parser.error("ULTRASTATE_GENERATOR names no generator")

    spec = f"{args.example}/spec"
    out = f"{args.example}/.larger"
    folder = ROOT / out
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    bug = f"{args.name}_bug"
    for name, config in ((args.name, args.config), (bug, args.control)):
        step([pathlib.Path(generator).resolve(), "--multiple_out_files", "--check_crate",
              f"--folder_out_name={name}", spec, f"{spec}/{config}", out], cwd=ROOT)
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    (folder / "Cargo.toml").write_text(manifest(root, [args.name, bug]), encoding="utf-8")
    shutil.copy(ROOT / "Cargo.lock", folder)
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve() / "larger"
    step(["cargo", "build", "--release", "--workspace"], cwd=folder,
         env={**os.environ, "CARGO_TARGET_DIR": str(target)})

    binaries = target / "release"
    receipt = [binaries / f"{args.name}_check", "receipt",
               f"--receipt={ROOT / args.example / 'out' / f'{args.name}.receipt.md'}",
               f"--control={binaries / f'{bug}_check'}"]
    if args.threads:
        receipt.append(f"--threads={args.threads}")
    if args.verify:
        receipt.append("--verify")
    step([ROOT / "scripts/watchdog.py", "--cap-mb", CAP_MB, "--seconds", SECONDS, "--", *receipt])


if __name__ == "__main__":
    main()
