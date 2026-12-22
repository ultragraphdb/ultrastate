#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Search a further configuration of an example with the example's covering search, the crate in its
folder `cover/`.

    ULTRASTATE_GENERATOR=target/release/gen scripts/example-cover.py \\
        examples/raft/raft_core raft_two_entries MCRaftClusterTerms.cfg [--violates=<claim>] \\
        [--compare] [--seconds=N] [--threads=N] [--cap-mb=N]

This serves a model too large for a full exploration. The script generates the model's crates, puts
a copy of `cover/` beside them that depends on them in place of the committed ones, and runs it. The
generator skips the obligations, and nothing compares `step` with `Step`.

The run fails when a claim is violated. With `--violates` the model is one that must fail: the run
fails unless the search reports the claim violated. With `--compare` the search is also held to a
full exploration, on N threads.
"""
import argparse
import re
import shutil
import sys

import exploration_record
from example_crates import ROOT, build, generator_of, output_of

# The status of the covering search when a claim is violated.
VIOLATED = 1


def pointed(manifest, core, name):
    """The manifest of the covering search with its dependencies on the crate `core` and its check
    crate led to those generated as `name`. ValueError when it has no such line."""
    for suffix in ("", "_check"):
        manifest, replaced = re.subn(
            rf'^{core}{suffix} = \{{ path = "[^"]*" \}}$',
            f'{core}{suffix} = {{ path = "../{name}{suffix}", package = "{name}{suffix}" }}',
            manifest, flags=re.MULTILINE)
        if replaced != 1:
            raise ValueError(f"the manifest of cover/ has no line for {core}{suffix}")
    return manifest


def core_of(manifest):
    """The core that the covering search depends on, by the name of its check crate."""
    match = re.search(r'^(\w+)_check = \{ path = ', manifest, re.MULTILINE)
    if not match:
        raise ValueError("the manifest of cover/ names no check crate")
    return match.group(1)


def main():
    parser = argparse.ArgumentParser(description="The covering search of a further model.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate to generate")
    parser.add_argument("config", help="its configuration, by file name")
    parser.add_argument("--violates", help="a claim the search must find violated")
    parser.add_argument("--compare", action="store_true", help="explore every state too")
    parser.add_argument("--seconds", type=int, default=600)
    parser.add_argument("--threads", type=int)
    parser.add_argument("--cap-mb", type=int, default=6000)
    args = parser.parse_args()
    generator = generator_of(parser)
    source = ROOT / args.example / "cover"
    text = (source / "Cargo.toml").read_text(encoding="utf-8")
    core = core_of(text)
    binary = f"{core}_cover"

    def beside(folder):
        shutil.copytree(source, folder / binary)
        (folder / binary / "Cargo.toml").write_text(pointed(text, core, args.name),
                                                    encoding="utf-8")
        return [binary]

    release = build(generator, args.example, [(args.name, args.config, ["--skip_obligations"])],
                    beside)
    flags = (["--compare"] if args.compare else []) \
        + ([f"--threads={args.threads}"] if args.threads else [])
    status, output = output_of([ROOT / "scripts/watchdog.py", "--cap-mb", args.cap_mb, "--seconds",
                                args.seconds, "--", release / binary, *flags])
    if not args.violates:
        sys.exit(status)
    if status != VIOLATED \
            or args.violates not in exploration_record.report(output)["violated"].split(", "):
        sys.exit(f"the model {args.config} must violate {args.violates}, and the run above does "
                 "not report it")
    print(f"{args.config} violates {args.violates}, as it must")


if __name__ == "__main__":
    main()
