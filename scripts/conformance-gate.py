#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Rerun the models of conformance/expected.tsv with tla-rs and compare each result with TLC's.

    TLA_RS=/path/to/tla-rs scripts/conformance-gate.py [--tier ci|all] [--only ID ...]
                                                       [--cap-mb 4000] [--workers auto]

TLA_RS names the tla-rs binary; without it, `tla-rs` is looked up on PATH. Each model runs on
its own, under scripts/watchdog.py with a cap on its resident memory. The gate parses tla-rs's
report (verdict, violated property, distinct and generated states, depth, counterexample length)
and compares every figure the table records; a dash in the table is not compared. tla-rs must
exit with status 0 exactly when it reports a pass, as TLC does. A violation runs at one worker,
because the states counted before the checker stops depend on search order; a pass runs at
`--workers`.

Before the models, two self-tests must fail as required, or the gate fails:
- the fixture conformance/fixtures/wrong-count.tsv records a wrong distinct count, and the gate
  must refuse it, naming the model and the count;
- PaxosCommit runs under a 64 MB cap, and the watchdog must end it, naming the cap and the peak.

`--tier ci` selects the models for every push; the default `all` adds the scheduled ones.
`--only` selects models by id, whatever their tier. Each run's output is kept in
target/conformance/<id>.log, the self-tests' in self-test-<id>.log.

Exits 1 if a self-test passes, or if any model differs from its record or ends past its cap.
"""
import argparse
import csv
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import watchdog  # noqa: E402

TABLE = ROOT / "conformance" / "expected.tsv"
FIXTURE = ROOT / "conformance" / "fixtures" / "wrong-count.tsv"
LOGS = ROOT / "target" / "conformance"
FIELDS = ("verdict", "property", "distinct", "generated", "depth", "trace")
NOT_RECORDED = "-"
SELF_TEST_MODEL, SELF_TEST_CAP_MB = "PaxosCommit", 64

PASS_LINE = "Model checking completed. No error has been found."
VIOLATIONS = (
    (re.compile(r"Error: Invariant (\S+) is violated\."), "invariant"),
    (re.compile(r"Error: Action property (.+) is violated\."), "action property"),
    (re.compile(r"Error: Temporal property (\S+) was violated\."), "temporal"),
    (re.compile(r"Error: Temporal properties were violated\.()"), "temporal"),
    (re.compile(r"Error: Deadlock reached\.()"), "deadlock"),
)
COUNTS = re.compile(r"^([\d,]+) states generated, ([\d,]+) distinct states found")
DEPTH = re.compile(r"^The depth of the complete state graph search is (\d+)\.")
STATE = re.compile(r"^State (\d+):")


def load(path):
    """The rows of a results table, as dicts keyed by its header."""
    with open(path, newline="") as f:
        lines = [line for line in f if not line.startswith("#")]
    return list(csv.DictReader(lines, delimiter="\t"))


def parse(output):
    """The figures of a TLC-style report, as strings; None for each one the report lacks."""
    found = dict.fromkeys(FIELDS)
    for line in output.splitlines():
        line = line.rstrip()
        if found["verdict"] is None:
            if line == PASS_LINE:
                found["verdict"] = "pass"
            for pattern, verdict in VIOLATIONS:
                match = pattern.fullmatch(line)
                if match:
                    found["verdict"], found["property"] = verdict, match.group(1) or None
            if found["verdict"] is None and line.startswith("Error: "):
                found["verdict"] = "error: " + line[len("Error: "):]
        if match := COUNTS.match(line):
            found["generated"] = match.group(1).replace(",", "")
            found["distinct"] = match.group(2).replace(",", "")
        elif match := DEPTH.match(line):
            found["depth"] = match.group(1)
        elif match := STATE.match(line):
            found["trace"] = match.group(1)
    return found


def differences(row, found):
    """One sentence per recorded figure the run does not reproduce."""
    out = []
    for field in FIELDS:
        expected = row[field]
        if expected == NOT_RECORDED:
            continue
        actual = found[field]
        if actual != expected:
            got = "not reported" if actual is None else f"is {actual}"
            out.append(f"{row['id']}: {field} {got}, TLC recorded {expected}")
    return out


def check(tla_rs, row, cap_mb, workers, seconds, log_name=None):
    """Run one model; return its failures, its figures and the watchdog's outcome. The output
    goes to LOGS/<log_name or id>.log."""
    model = ROOT / row["dir"]
    command = [tla_rs, row["spec"], "--config", row["config"], "--workers",
               "1" if row["verdict"] != "pass" else workers]
    if row["library"] != NOT_RECORDED:
        command += ["--library", str(ROOT / row["library"])]
    LOGS.mkdir(parents=True, exist_ok=True)
    log = LOGS / f"{log_name or row['id']}.log"
    with open(log, "w") as out:
        outcome = watchdog.run(command, cap_mb, seconds, stdout=out, stderr=subprocess.STDOUT,
                               cwd=model)
    found = parse(log.read_text(errors="replace"))
    if outcome.ended_by_watchdog():
        return [f"{row['id']}: {outcome.sentence()}"], found, outcome
    failures = differences(row, found)
    # TLC's exit status is 0 after a pass and names the error otherwise; tla-rs follows it.
    if (found["verdict"] == "pass") != (outcome.status == 0):
        failures.append(f"{row['id']}: {found['verdict'] or 'no verdict'}, "
                        f"but tla-rs exited with status {outcome.status}")
    return failures, found, outcome


def describe(found):
    figures = [found["verdict"] or "no verdict"]
    if found["property"]:
        figures.append(found["property"])
    figures += [f"{name} {found[name]}" for name in ("distinct", "generated", "depth", "trace")
                if found[name] is not None]
    return ", ".join(figures)


def self_tests(tla_rs, table, workers):
    """Run both refusals; return the failures of the gate itself, empty if both refused."""
    failures = []
    for row in load(FIXTURE):
        refused, _, _ = check(tla_rs, row, 4000, workers, 600, f"self-test-{row['id']}")
        wrong = [line for line in refused
                 if line.startswith(f"{row['id']}: distinct ")]
        if wrong:
            print(f"self-test: the fixture is refused: {wrong[0]}")
        else:
            failures.append(f"self-test: the fixture {row['id']} with a wrong distinct count "
                            f"was not refused for that count ({refused or 'it passed'})")
    row = next(row for row in table if row["id"] == SELF_TEST_MODEL)
    refused, _, outcome = check(tla_rs, row, SELF_TEST_CAP_MB, workers, 600,
                                f"self-test-{row['id']}")
    cap = f"memory cap of {SELF_TEST_CAP_MB} MB"
    if outcome.reason == "memory" and refused and cap in refused[0] and "peak" in refused[0]:
        print(f"self-test: the watchdog ends a run: {refused[0]}")
    else:
        failures.append(f"self-test: {row['id']} under a {SELF_TEST_CAP_MB} MB cap was not "
                        f"ended by the watchdog ({outcome.sentence()})")
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--tier", choices=("ci", "all"), default="all")
    parser.add_argument("--only", nargs="+", metavar="ID", help="run only these models")
    parser.add_argument("--cap-mb", type=int, default=4000, help="memory cap of each run")
    parser.add_argument("--seconds", type=float, default=3600, help="wall time cap of each run")
    parser.add_argument("--workers", default="auto", help="tla-rs workers for a model that passes")
    args = parser.parse_args()

    named = os.environ.get("TLA_RS")
    tla_rs = shutil.which(named or "tla-rs")
    if not tla_rs:
        sys.exit(f"conformance gate: TLA_RS={named} is no executable" if named else
                 "conformance gate: set TLA_RS to the tla-rs binary, or put tla-rs on PATH")
    version = subprocess.run([tla_rs, "--version"], capture_output=True, text=True).stdout.strip()
    print(f"conformance gate: {tla_rs} ({version}), cap {args.cap_mb:,} MB, tier {args.tier}")

    table = load(TABLE)
    failures = self_tests(tla_rs, table, args.workers)
    rows = [row for row in table
            if (row["id"] in args.only if args.only else args.tier == "all" or row["tier"] == "ci")]
    if args.only and len(rows) != len(args.only):
        known = {row["id"] for row in table}
        failures += [f"{name}: not in {TABLE.relative_to(ROOT)}" for name in args.only
                     if name not in known]

    for row in rows:
        failed, found, outcome = check(tla_rs, row, args.cap_mb, args.workers, args.seconds)
        mark = "FAIL" if failed else "ok"
        print(f"{mark:4}  {row['id']:17} {describe(found):60} "
              f"{outcome.wall_s:7.2f} s {outcome.peak_mb:7.0f} MB", flush=True)
        failures += failed

    if failures:
        print(f"\nconformance gate failed ({len(failures)}); outputs in {LOGS.relative_to(ROOT)}:")
        for line in failures:
            print(f"  {line}")
        sys.exit(1)
    print(f"\nconformance gate passed: {len(rows)} models agree with TLC's records")


if __name__ == "__main__":
    main()
