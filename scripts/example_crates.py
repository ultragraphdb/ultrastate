# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Crates generated from an example's further configurations, for `example-receipt.py` and
`example-explore.py`.

A core holds its model's constants, so another configuration takes a crate of its own. These are
generated into the example's folder `.receipt/`, which git ignores, and built there as a workspace
with the repository's dependencies, lints, profile and lock file.
"""
import os
import pathlib
import re
import shutil
import subprocess
import sys

import spec_paths

ROOT = pathlib.Path(__file__).resolve().parent.parent


def manifest(root, names, others=()):
    """The repository's manifest `root` with the crates `names`, their check crates and the crates
    `others` as the members, and each dependency given by a path found from any folder."""
    members = ", ".join([f'"{name}", "{name}_check"' for name in names]
                        + [f'"{other}"' for other in others])
    text, replaced = re.subn(r"members = \[.*?\]", f"members = [{members}]", root, count=1,
                             flags=re.DOTALL)
    if replaced != 1:
        raise ValueError("the repository's Cargo.toml lists no members")
    return re.sub(r'path = "(crates/[^"]+)"', lambda m: f'path = "{ROOT / m[1]}"', text)


def generation(generator, example, name, config, flags=()):
    """The command that generates the crate `name` and its check crate from the configuration
    `config` of `example`, whose folders its `config.path` names, into its folder `.receipt/`."""
    paths = spec_paths.read(ROOT / example)
    return [generator, "--multiple_out_files", *flags, "--check_crate",
            f"--folder_out_name={name}", paths["spec"], paths["config"] / config,
            ROOT / example / ".receipt"]


def step(command, **options):
    """Runs `command`, and ends the script with its status if it fails."""
    status = subprocess.run([str(part) for part in command], check=False, **options).returncode
    if status != 0:
        sys.exit(status)


def output_of(command):
    """The status of `command` and its standard output, which it prints after the command ends."""
    done = subprocess.run([str(part) for part in command], check=False, stdout=subprocess.PIPE,
                          text=True)
    print(done.stdout, end="", flush=True)
    return done.returncode, done.stdout


def generator_of(parser):
    """The generator `ULTRASTATE_GENERATOR` names; without one, `parser` ends the script."""
    generator = os.environ.get("ULTRASTATE_GENERATOR")
    if not generator:
        parser.error("ULTRASTATE_GENERATOR names no generator")
    return pathlib.Path(generator).resolve()


def target_folder():
    """Cargo's target folder."""
    return pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()


def build(generator, example, crates, beside=None):
    """Generates and builds `crates`, each a name, a configuration and the generator's flags, in
    the place of the former content of `.receipt/`; returns the folder of their check binaries.
    `beside`, if given, adds further crates to the folder it is called with, and returns their
    names."""
    folder = ROOT / example / ".receipt"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    for name, config, flags in crates:
        step(generation(generator, example, name, config, flags), cwd=ROOT)
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    names = [name for name, _, _ in crates]
    others = beside(folder) if beside else ()
    (folder / "Cargo.toml").write_text(manifest(root, names, others), encoding="utf-8")
    shutil.copy(ROOT / "Cargo.lock", folder)
    scratch = target_folder() / "receipt"
    step(["cargo", "build", "--release", "--workspace"], cwd=folder,
         env={**os.environ, "CARGO_TARGET_DIR": str(scratch)})
    return scratch / "release"
