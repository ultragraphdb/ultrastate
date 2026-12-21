#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Rerun the models of conformance/expected.tsv with tla-rs and compare each result with TLC's.

    TLA_RS=/path/to/tla-rs scripts/conformance-gate.py [--tier ci|all | --all | --only ID ...]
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
conformance/refused/gate.txt must list the errors of these self-tests, and no others.

The table itself must be well formed: every row has an id of its own, records a verdict and both
counts, and names a tier, `ci` or `scheduled`; the fixture holds at least one row. The tla-rs
commit CI installs (TLA_RS_REV in .github/workflows/conformance.yml) must equal the workspace's pin
in Cargo.toml. `tla-rs --version` names no commit, so a local run gates whatever binary TLA_RS
names.

The gate checks the `ci` rows and the scheduled rows without a current entry in
conformance/scheduled.receipt.md (scripts/scheduled_models.py), and names the rows it skips.
`--tier ci` selects the `ci` rows alone, `--all` every row, and `--only` rows by id, whatever their
tier. Each run's output is kept in target/conformance/<id>.log, the self-tests' in
self-test-<id>.log.

After the models, the gate writes the receipt, also when a model failed: an entry for each scheduled
row that passed, and for each current one it did not check. A row whose files changed during the run
gets none, and the gate fails. The receipt stays as it is
- when a self-test, the table, the list or the pins fail;
- with `--tier ci`, and with `--only` when no scheduled row ran or an entry would be lost.

Exits 1 if a self-test passes, the list or the table is wrong, the pins disagree, or any model
differs from its record, ends past its cap or changes during the run.
"""
import argparse
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import receipt_binary  # noqa: E402
import scheduled_models  # noqa: E402
import watchdog  # noqa: E402
from scheduled_models import NOT_RECORDED, folders, load  # noqa: E402

TABLE = ROOT / scheduled_models.TABLE
CARGO = ROOT / "Cargo.toml"
WORKFLOW = ROOT / ".github" / "workflows" / "conformance.yml"
FIXTURE = ROOT / "conformance" / "fixtures" / "wrong-count.tsv"
LOGS = ROOT / "target" / "conformance"
FIELDS = ("verdict", "property", "distinct", "generated", "depth", "trace")
ALWAYS_RECORDED = ("verdict", "distinct", "generated")
TIERS = ("ci", "scheduled")
SELF_TEST_MODEL, SELF_TEST_CAP_MB = "PaxosCommit", 64
# The self-tests, each with the error it plants, as conformance/refused/gate.txt lists them.
SELF_TESTS = (
    ("wrong-count", "a row records a count of distinct states that the model does not have"),
    ("memory-cap", "a model takes more memory than its cap"),
)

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


def validate(rows, path):
    """One sentence per malformed row of a results table: a verdict or count left as a dash, an
    unknown tier, or the id of an earlier row. A table without rows is malformed too."""
    name = path.relative_to(ROOT)
    if not rows:
        return [f"{name}: no rows"]
    out, seen = [], set()
    for row in rows:
        if row["id"] in seen:
            out.append(f"{name}: {row['id']}: more than one row")
        seen.add(row["id"])
        out += [f"{name}: {row['id']}: {field} is not recorded" for field in ALWAYS_RECORDED
                if row[field] in (NOT_RECORDED, "", None)]
        if row["tier"] not in TIERS:
            out.append(f"{name}: {row['id']}: tier {row['tier']} is none of {', '.join(TIERS)}")
    return out


def listed():
    """One sentence for each error that the list of refused errors or the self-tests lack."""
    gate = scheduled_models.GATE
    if not (ROOT / gate).is_file():
        return [f"{gate} does not exist"]
    text = (ROOT / gate).read_text(encoding="utf-8")
    lines = [tuple(line.split("\t")) for line in text.split("\n")
             if line.strip() and line[0] != "#"]
    return ([f"{gate} does not list: {': '.join(test)}" for test in SELF_TESTS
             if test not in lines]
            + [f"no self-test plants the error of {gate}: {': '.join(line)}"
               for line in lines if line not in SELF_TESTS])


def pins(cargo_text, workflow_text):
    """One sentence if the tla-rs commit CI installs differs from the workspace's pin, or if
    either is missing."""
    cargo = set(re.findall(r'^tla-tools-[\w-]+ = \{ git = "[^"]+", rev = "([0-9a-f]+)" \}',
                           cargo_text, re.MULTILINE))
    workflow = set(re.findall(r"^\s*TLA_RS_REV: ([0-9a-f]+)\s*$", workflow_text, re.MULTILINE))
    if len(cargo) != 1 or workflow != cargo:
        return [f"tla-rs pins disagree: Cargo.toml {sorted(cargo) or 'none'}, "
                f"{WORKFLOW.name} TLA_RS_REV {sorted(workflow) or 'none'}"]
    return []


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
    model, libraries = folders(row)
    command = [tla_rs, row["spec"], "--config", row["config"], "--workers",
               "1" if row["verdict"] != "pass" else workers]
    for library in libraries:
        command += ["--library", str(library)]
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
    fixture = load(FIXTURE)
    failures = validate(fixture, FIXTURE)
    for row in fixture:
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


def select(table, args, stale):
    """The rows to check, and the scheduled rows left out because their entry is current. `stale`
    holds the ids of the scheduled rows without one."""
    if args.only:
        return [row for row in table if row["id"] in args.only], []
    if args.all:
        return table, []
    ci = [row for row in table if row["tier"] == "ci"]
    if args.tier == "ci":
        return ci, []
    current = [row for row in table if row["tier"] != "ci" and row["id"] not in stale]
    return [row for row in table if row not in current], current


def write_receipt(before, stale, checked, passed, only):
    """Writes the receipt of the scheduled models, with an entry for each row of `passed` and for
    each one neither in `stale` nor in `checked`; returns one sentence for each entry left out
    because its files changed since `before`, the checkout at the start of the run. All arguments
    but `before` and `only` are ids. With `only`, a receipt that would lose an entry stays."""
    try:
        after = scheduled_models.Checkout(ROOT)
    except (OSError, ValueError) as error:
        return [f"{scheduled_models.FILE}: not written: {error}"]
    if after.top != before.top:
        return [f"{scheduled_models.FILE}: not written, the pin of tla-rs or "
                f"{scheduled_models.GATE} changed during the run"]
    wanted = [name for name in before.rows
              if name in passed or name not in stale and name not in checked]
    held = [name for name in wanted
            if name in before.entries and before.entries[name] == after.entries.get(name)]
    failures = [f"{name}: no entry: " + (before.unread.get(name) or after.unread.get(name)
                                         or "its files changed during the run")
                for name in wanted if name not in held]
    file = ROOT / scheduled_models.FILE
    old = file.read_bytes().decode("utf-8", errors="replace") if file.is_file() else None
    lost = set(scheduled_models.split(old or "")[1]) - set(held)
    if only and lost:
        print(f"{scheduled_models.FILE}: not written, it would lose {', '.join(sorted(lost))}")
        return failures
    new = scheduled_models.text_of(before, held)
    if receipt_binary.output(["seal", "-"], ROOT, new) != old and (held or old is not None):
        receipt_binary.seal(file, new)
        print(f"{scheduled_models.FILE}: written, {len(held)} of {len(before.rows)} scheduled "
              "models have an entry")
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    which = parser.add_mutually_exclusive_group()
    which.add_argument("--tier", choices=("ci", "all"), default="all",
                       help="ci: the rows of every push; all, the default: also the scheduled rows "
                            "without a current entry in the receipt")
    which.add_argument("--all", action="store_true", help="every row, current or not")
    which.add_argument("--only", nargs="+", metavar="ID", help="run only these models")
    parser.add_argument("--cap-mb", type=int, default=4000, help="memory cap of each run")
    parser.add_argument("--seconds", type=float, default=3600, help="wall time cap of each run")
    parser.add_argument("--workers", default="auto", help="tla-rs workers for a model that passes")
    args = parser.parse_args()

    named = os.environ.get("TLA_RS")
    tla_rs = shutil.which(named or "tla-rs")
    if not tla_rs:
        sys.exit(f"conformance gate: TLA_RS={named} is no executable" if named else
                 "conformance gate: set TLA_RS to the tla-rs binary, or put tla-rs on PATH")
    LOGS.mkdir(parents=True, exist_ok=True)
    with open(LOGS / "version.log", "w") as out:
        watchdog.run([tla_rs, "--version"], 100, 60, stdout=out, stderr=subprocess.STDOUT)
    version = (LOGS / "version.log").read_text(errors="replace").strip()
    rows_of = "every row" if args.all else "chosen rows" if args.only else f"tier {args.tier}"
    print(f"conformance gate: {tla_rs} ({version}), cap {args.cap_mb:,} MB, {rows_of}")

    # Read before the table, so that the receipt names no row that the gate did not hold tla-rs to.
    try:
        before = scheduled_models.Checkout(ROOT)
        stale = scheduled_models.stale(ROOT)
    except ValueError as error:
        sys.exit(f"conformance gate: {error}")
    table = load(TABLE)
    failures = validate(table, TABLE) + pins(CARGO.read_text(), WORKFLOW.read_text()) + listed()
    failures += self_tests(tla_rs, table, args.workers)
    if args.only:
        known = {row["id"] for row in table}
        failures += [f"{name}: not in {TABLE.relative_to(ROOT)}" for name in args.only
                     if name not in known]
    trusted = not failures

    rows, current = select(table, args, stale)
    for row in current:
        print(f"skip  {row['id']:17} its entry in {scheduled_models.FILE} is current")
    passed = set()
    for row in rows:
        failed, found, outcome = check(tla_rs, row, args.cap_mb, args.workers, args.seconds)
        mark = "FAIL" if failed else "ok"
        print(f"{mark:4}  {row['id']:17} {describe(found):60} "
              f"{outcome.wall_s:7.2f} s {outcome.peak_mb:7.0f} MB", flush=True)
        failures += failed
        if not failed:
            passed.add(row["id"])
    checked = {row["id"] for row in rows}
    if trusted and (checked & set(before.rows) if args.only else args.tier != "ci"):
        failures += write_receipt(before, stale, checked, passed, args.only)

    if failures:
        print(f"\nconformance gate failed ({len(failures)}); outputs in {LOGS.relative_to(ROOT)}:")
        for line in failures:
            print(f"  {line}")
        sys.exit(1)
    print(f"\nconformance gate passed: {len(rows)} models agree with TLC's records"
          + (f", {len(current)} skipped" if current else ""))


if __name__ == "__main__":
    main()
