#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Explore every state of a core generated from a further configuration of an example.

    ULTRASTATE_GENERATOR=target/release/gen scripts/example-explore.py \\
        examples/vsr vsr_views MCVsrClusterViews.cfg [--violates=<claim>] [--record] \\
        [--claims=<claim>,...] [--seconds=N] [--threads=N] [--cap-mb=N]

This serves a model too large for tla-rs. The generator checks the obligations; the check binary
then compares `step` with `Step` on every pair the obligations admit and on those of the first
300,000 states, and explores every state, where each claim must hold.

With `--violates` the model is one that must fail: the script skips the obligations and the
comparisons, and fails unless the exploration is complete and reports the claim violated.

With `--claims` the exploration must evaluate each claim named. The generator leaves a claim that it
cannot translate out of the crate and does not fail, and the exploration would pass without it.

With `--record` a run that passes writes `out/<name>.exploration.md`, whose text
scripts/exploration_record.py gives. It writes nothing and fails when a file it would name changed
during the run, or when the generator was built with another list of refused errors than the
checkout's.

Exits with the status of the first step that fails.
"""
import argparse
import sys

import exploration_record as record
import receipt_binary
import spec_paths
from example_crates import ROOT, build, generator_of, output_of

STEPS = [["obligation_steps"], ["steps", "--max_states=300000"]]


def violated(output):
    """The claims the report `output` of a complete exploration names as violated; none for an
    exploration that did not complete."""
    lines = record.report(output)
    if lines.get("ended") != "complete":
        return []
    return [claim for claim in lines.get("violated", "none").split(", ") if claim != "none"]


def depends(args, core=None):
    """What the file of the run depends on, as the checkout holds it, with the core in the folder
    `core` if given; ends the script when that cannot be told."""
    try:
        return record.depends(ROOT / args.example, args.config, core)
    except (OSError, ValueError) as error:
        sys.exit(f"no exploration file for {args.name}: {error}")


def explore(args, run):
    """Runs the modes of the check binary that the command `run` starts, and returns the report of
    each; ends the script when one fails."""
    reports = {}
    threads = [f"--threads={args.threads}"] if args.threads else []
    for mode in [["plain"]] if args.violates else STEPS + [["plain"]]:
        status, output = output_of([*run, *mode, *threads])
        if status != 0 and not args.violates:
            sys.exit(status)
        reports[mode[0]] = record.report(output)
    if args.violates:
        if args.violates not in violated(output):
            sys.exit(f"the model {args.config} must violate {args.violates}, and the run above "
                     "does not report it")
        print(f"{args.config} violates {args.violates}, as it must")
    return reports


def lacking(claims, check_crate):
    """Those of `claims` that the generated check crate does not evaluate."""
    evaluated = record.claims_of(check_crate)
    return [claim for claim in claims if claim not in evaluated]


def main():
    parser = argparse.ArgumentParser(description="Every state of a further model of an example.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate to generate")
    parser.add_argument("config", help="its configuration, by file name")
    parser.add_argument("--violates", help="a claim the exploration must find violated")
    parser.add_argument("--claims", type=lambda names: names.split(","), default=[],
                        help="claims the exploration must evaluate")
    parser.add_argument("--record", action="store_true", help="write out/<name>.exploration.md")
    parser.add_argument("--seconds", type=int, default=1800)
    parser.add_argument("--threads", type=int)
    parser.add_argument("--cap-mb", type=int, default=14000)
    args = parser.parse_args()
    generator = generator_of(parser)

    read = depends(args) if args.record else None
    flags = ["--skip_obligations"] if args.violates else []
    release = build(generator, args.example, [(args.name, args.config, flags)])
    core = ROOT / args.example / ".receipt" / args.name
    check_crate = core.with_name(f"{args.name}_check")
    if missing := lacking(args.claims, check_crate):
        sys.exit(f"the generated crate does not evaluate {', '.join(missing)}")
    if args.record:
        named = depends(args, core)
        if (record.ERRORS, record.CHECKS, record.refused_of(check_crate)) not in named:
            sys.exit(f"no exploration file for {args.name}: the generator was built with another "
                     f"{record.CHECKS}")
    reports = explore(args, [ROOT / "scripts/watchdog.py", "--cap-mb", args.cap_mb, "--seconds",
                             args.seconds, "--", release / f"{args.name}_check"])
    if not args.record:
        return
    if [thing for thing in named if thing[0] != record.CORE] != read \
            or depends(args, core) != named:
        sys.exit(f"no exploration file for {args.name}: a file it names changed during the run")
    file = spec_paths.read(ROOT / args.example)["out"] / f"{args.name}.exploration.md"
    receipt_binary.seal(file, record.text_of(args.name, args.config, named,
                                             record.bounds_of(core), record.claims_of(check_crate),
                                             reports, args.violates))
    print(f"exploration: written to {file}")


if __name__ == "__main__":
    main()
