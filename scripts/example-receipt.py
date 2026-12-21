#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Write or verify the receipt of an example, with its bug control.

    ULTRASTATE_GENERATOR=target/release/gen scripts/example-receipt.py \\
        examples/paxos/paxos_multi paxos_multi [--control=MCParliamentClusterBuggy.cfg] \\
        [--config=<model config>] [--seconds=N] [--threads=N] [--verify]

The bug control is the core generated from the configuration `--control`, the model with the
deliberate bug, without its obligations. The receipt is the committed crate's, `out/<name>`. With
`--config` it is that of a core the script generates too, from that configuration.

The check binary's mode `receipt` then writes `out/<name>.receipt.md`, or with `--verify` fails
unless the committed one agrees. It is given the list of the errors the checks refuse,
`conformance/refused/checks.txt`, and runs under the watchdog for at most `--seconds`.

Exits with the status of the first step that fails.
"""
import argparse

import spec_paths
from example_crates import ROOT, build, generator_of, step, target_folder

# The list of the errors the checks refuse, which the check binary names in the receipt.
CHECKS = "conformance/refused/checks.txt"


def main():
    parser = argparse.ArgumentParser(description="The receipt of an example.")
    parser.add_argument("example", help="the example's folder, from the repository's root")
    parser.add_argument("name", help="the name of the crate and of its receipt")
    parser.add_argument("--control", help="the configuration with the bug, by file name")
    parser.add_argument("--config", help="generate the crate too, from the configuration of this name")
    parser.add_argument("--seconds", type=int, default=3600)
    parser.add_argument("--threads", type=int)
    parser.add_argument("--cap-mb", type=int, default=8000)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    generator = generator_of(parser)

    bug, crates = f"{args.name}_bug", []
    if args.control:
        crates.append((bug, args.control, ["--skip_obligations"]))
    if args.config:
        crates.append((args.name, args.config, []))
    generated = build(generator, args.example, crates) if crates else None
    if not args.config:
        step(["cargo", "build", "--release", "-p", f"{args.name}_check"], cwd=ROOT)

    release = generated if args.config else target_folder() / "release"
    receipt = [release / f"{args.name}_check", "receipt",
               f"--receipt={spec_paths.read(ROOT / args.example)['out'] / args.name}.receipt.md",
               f"--refused={ROOT / CHECKS}"]
    if args.control:
        receipt.append(f"--control={generated / f'{bug}_check'}")
    if args.threads:
        receipt.append(f"--threads={args.threads}")
    if args.verify:
        receipt.append("--verify")
    step([ROOT / "scripts/watchdog.py", "--cap-mb", args.cap_mb, "--seconds", args.seconds, "--",
          *receipt])


if __name__ == "__main__":
    main()
