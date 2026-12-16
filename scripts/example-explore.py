#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Explore every state of a core generated from a further configuration of an example.

    ULTRASTATE_GENERATOR=target/release/gen scripts/example-explore.py \\
        examples/vsr vsr_views MCVsrClusterViews.cfg [--violates=<claim>] \\
        [--seconds=N] [--threads=N] [--cap-mb=N]

This serves a model too large for tla-rs. The generator checks the obligations; the check binary
then compares `step` with `Step` on every pair the obligations admit and on those of the first
300,000 states, and explores every state, where each claim must hold.

With `--violates` the model is one that must fail: the script skips the obligations and the
comparisons, and fails unless the exploration is complete and reports the claim violated.

Exits with the status of the first step that fails.
"""
import argparse
import subprocess
import sys

from example_crates import ROOT, build, generator_of, step

STEPS = [["obligation_steps"], ["steps", "--max_states=300000"]]


def violated(output):
    """The claims the report `output` of a complete exploration names as violated; none for an
    exploration that did not complete."""
    lines = dict(line.split(": ", 1) for line in output.splitlines() if ": " in line)
    if lines.get("ended") != "complete":
        return []
    return [claim for claim in lines.get("violated", "none").split(", ") if claim != "none"]


def main():
    parser = argparse.ArgumentParser(description="Every state of a further model of an example.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate to generate")
    parser.add_argument("config", help="its configuration, in the example's spec/")
    parser.add_argument("--violates", help="a claim the exploration must find violated")
    parser.add_argument("--seconds", type=int, default=1800)
    parser.add_argument("--threads", type=int)
    parser.add_argument("--cap-mb", type=int, default=14000)
    args = parser.parse_args()
    generator = generator_of(parser)

    flags = ["--skip_obligations"] if args.violates else []
    release = build(generator, args.example, [(args.name, args.config, flags)])
    run = [ROOT / "scripts/watchdog.py", "--cap-mb", args.cap_mb, "--seconds", args.seconds, "--",
           release / f"{args.name}_check"]
    threads = [f"--threads={args.threads}"] if args.threads else []
    if not args.violates:
        for mode in STEPS + [["plain"]]:
            step([*run, *mode, *threads])
        return
    done = subprocess.run([str(part) for part in [*run, "plain", *threads]], check=False,
                          stdout=subprocess.PIPE, text=True)
    print(done.stdout, end="")
    if args.violates not in violated(done.stdout):
        sys.exit(f"the model {args.config} must violate {args.violates}, and the run above does "
                 "not report it")
    print(f"{args.config} violates {args.violates}, as it must")


if __name__ == "__main__":
    main()
