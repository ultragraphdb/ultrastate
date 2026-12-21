# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The file `out/<name>.exploration.md` that scripts/example-explore.py writes: what it depends on,
read from the checkout, and its text, from the reports of the check binary.

A report is the lines `<name>: <value>` a run of the check binary prints. The binary
`ultrastate_receipts` (scripts/receipt_binary.py) gives what the file depends on.
"""
import re

import receipt_binary
from example_crates import ROOT

CHECKS = "conformance/refused/checks.txt"
CORE = "Core"
ERRORS = "Refused errors"
NAMED = re.compile(r"^- ([^`]+) `([^`]+)`: `([^`]+)`$", re.MULTILINE)

# The core's claims as the check crate gives them to the exploration, and the hash of the list of
# refused errors its generator was built with.
CLAIM = re.compile(r'\bProperty::always\(\s*"(\w+)"')
REFUSED = re.compile(r'\bREFUSED_SHA256: &str =\s*"([0-9a-f]{64})"')


def report(output):
    """The lines of the report `output` by name."""
    return dict(line.split(": ", 1) for line in output.splitlines() if ": " in line)


def depends(example, config, core):
    """What an exploration of the model `config` depends on, as the checkout holds it: each kind,
    name and value. `example` is the example's folder, and `core` is the folder of the core, or
    None to leave it out. ValueError when a file is missing."""
    arguments = ["names", "model", example, config]
    if core:
        arguments += ["--core", f"{core.name}={core}"]
    return NAMED.findall(receipt_binary.output(arguments, ROOT))


def line(kind, name, value):
    """The line that names one thing the file depends on."""
    return f"- {kind} `{name}`: `{value}`"


def sources_of(check_crate):
    """The text of every source file of the generated check crate."""
    return "\n".join(file.read_text(encoding="utf-8")
                     for file in sorted((check_crate / "src").rglob("*.rs")))


def claims_of(check_crate):
    """The claims the exploration checks in every state, in their order."""
    return CLAIM.findall(sources_of(check_crate))


def refused_of(check_crate):
    """The SHA-256 of the list of refused errors that the check crate holds; None without one."""
    match = REFUSED.search(sources_of(check_crate))
    return match.group(1) if match else None


def bounds_of(core):
    """The model's constants, from the header of the core's manifest."""
    match = re.search(r"^# Model: +(.+)$", (core / "Cargo.toml").read_text(encoding="utf-8"),
                      re.MULTILINE)
    return match.group(1) if match else "none"


def number(text):
    """The digits `text` grouped by thousands."""
    return f"{int(text):,}"


def spans(names):
    """`names` as code spans, joined by commas and a final "and"."""
    quoted = [f"`{name}`" for name in names]
    return " and ".join([", ".join(quoted[:-1]), quoted[-1]]) if len(quoted) > 1 else quoted[0]


def outcome(claims, must, violated):
    """The lines on the claims the exploration checked: `must`, the one the model has to violate if
    any, the others in `violated`, and those that held."""
    held = [claim for claim in claims if claim not in violated]
    others = [claim for claim in violated if claim != must]
    lines = []
    if must:
        lines.append(f"- **Violated.** The model must violate `{must}`, and does: the exploration "
                     "reached a state in which it does not hold.")
    if others:
        lines.append(f"- **Violated too.** {spans(others)}.")
    if held:
        lines.append(f"- **Claims of the generated cluster.** {spans(held)} "
                     f"{'hold' if len(held) > 1 else 'holds'} in every state explored.")
    return lines


def agreement(obligations, steps):
    """The lines on the pairs of node and event on which `step` was compared with `Step`, from the
    reports of the modes `obligation_steps` and `steps`."""
    states = (f"all {number(steps['states'])} states" if steps["ended"] == "complete"
              else f"the first {number(steps['max states'])} states")
    return [
        "- **Obligations.** The generator checked the obligations of the model before it wrote the "
        "core.",
        "- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on "
        "every pair of node and event the obligations admit: "
        f"{number(obligations['pairs admitted'])} admitted, {number(obligations['pairs checked'])} "
        "compared.",
        "- **Step agreement on reachable pairs.** They agree on every distinct pair the "
        f"exploration applies in {states}: {number(steps['pairs applied'])} applied, "
        f"{number(steps['pairs checked'])} compared."]


def text_of(name, config, named, bounds, claims, reports, must=None):
    """The text of the file, without the line of its own hash. `named` is what it depends on, and
    `reports` gives the report of each mode that ran: `plain`, and `obligation_steps` and `steps`
    unless the model must violate the claim `must`."""
    plain = reports["plain"]
    compared = "steps" in reports
    violated = [claim for claim in plain["violated"].split(", ") if claim != "none"]
    not_compared = [] if compared else [
        "- Step agreement: `step` was not compared with `Step` on any pair, and the obligations "
        "were skipped."]
    lines = [
        f"# Exploration of `{name}`", "",
        "Written by `scripts/example-explore.py --record` from the reports of "
        f"`{name}_check`, after the run passed; a run that fails writes no file.", "",
        "## Model", "",
        f"- Configuration: `{config}`, root module `{config.removesuffix('.cfg')}`",
        f"- Bounds: {bounds}", "",
        "## Claims", "",
        "Each claim holds within the bounds above.", "",
        "- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated "
        f"cluster: {number(plain['states'])} states, {number(plain['steps'])} steps, depth "
        f"{number(plain['depth'])}.",
        *outcome(claims, must, violated),
        *(agreement(reports["obligation_steps"], reports["steps"]) if compared else []), "",
        "## Not claimed", "",
        "- Anything outside the bounds.",
        "- A model check of the specification: `tla-rs` did not search the model.",
        "- Equal successors: the successor sets were not compared.",
        *not_compared,
        "- An invariant or a property of the configuration that no claim above names.", "",
        "## Sources", "",
        "The claims depend on the specification, the core and the errors the checks refuse, each "
        "by its SHA-256, and on `tla-rs`, by its commit:", "",
        *(line(*thing) for thing in named), "",
        "A file of the specification counts whole, comments included; the core counts by the code "
        "below the headers of its files.", "",
        "## Run", "",
        f"- Threads: {plain['threads']}",
        *(f"- {mode}: {float(found['seconds']):.1f} s" for mode, found in reports.items())]
    return "\n".join(lines) + "\n\n"
