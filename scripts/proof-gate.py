#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Check the TLAPS proofs of the examples, refuse one that only looks proved, and record the others.

    TLA_RS=/path/to/tla-rs [TLAPM=/path/to/tlapm] scripts/proof-gate.py
        [--all | --recorded] [--jobs N] [--stretch 2] [--cap-mb 6000] [--seconds 3600]
    scripts/proof-gate.py --print-rev      the pinned commit of tlapm, and nothing else

TLAPM names the prover; without it, `tlapm` is looked up on PATH and in ~/.local/opt/tlapm/bin,
where scripts/install-tlapm.sh puts it. Its commit must be TLAPM_REV.

An example's proofs are the modules in `proof/` beside its `config.path`. Once they pass, the gate
writes their record, `proof/proof.receipt.md` (scripts/proof_records.py). It proves the examples
whose record is missing or not current; with `--all` every example; with `--recorded` those whose
record exists and is not current, and where there is none it ends at once and needs no tool. A
failing example keeps the record it had, and so does one whose files change while the gate runs.

The gate fails unless, for each example it proves:
- `tlapm --strict` proves every obligation of every module, from an empty cache, under
  scripts/watchdog.py: no step failed, omitted or without a proof;
- no module names a theorem that only the specification states. `tlapm` accepts such a citation,
  proved or not;
- the assumptions in force, those of the proof modules and of every module they extend, are those
  `proof/assumptions.txt` lists, a line `<module>: <assumption>` each. `tlapm` accepts any;
- tla-rs evaluates each of them to true, in the module that states it. The modules
  `proof/*Assumptions.tla` extend the stating modules, and their configurations give the constants;
- the gate can read every module as tlapm does (scripts/tla_text.py), and no module of a `proof/`
  folder is left out.
TLAPS's own library is trusted, and found before a module of the same name elsewhere.

First, each case in conformance/fixtures/proofs must be refused for its own reason, and
conformance/refused/proofs.txt must list the same cases, or the gate fails and writes no record.
`--stretch` multiplies the provers' time limits, for a slow or busy machine. Outputs are in
target/proofs.
"""
import argparse
import concurrent.futures
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import proof_records  # noqa: E402
import receipts  # noqa: E402
import spec_paths  # noqa: E402
import tla_text  # noqa: E402
import watchdog  # noqa: E402

# The commit of https://github.com/tlaplus/tlapm that checks the proofs. Change it only together
# with a passing gate.
TLAPM_REV = "bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e"
INSTALLED = pathlib.Path.home() / ".local" / "opt" / "tlapm" / "bin" / "tlapm"
EXAMPLES = ROOT / "examples"
FIXTURES = ROOT / "conformance" / "fixtures" / "proofs"
WORK = ROOT / "target" / "proofs"
# The list of the assumptions, and what the names of the modules that evaluate them end in.
LIST, MODEL = proof_records.LIST, "Assumptions"
# The modules tlapm knows without a file in its library.
BUILT_IN = {"Naturals", "Integers", "Reals", "Sequences", "TLC"}
# Each fixture with a part of the sentence that must refuse it.
REFUSALS = {
    "omitted-step": "Omitted proof at OmittedStep.tla:",
    "missing-proof": "Missing proof at MissingProof.tla:",
    "false-theorem": "not proved: FalseTheorem.tla:",
    "unproved-citation": "UnprovedCitation cites Stated, which Specification states without a "
                         "checked proof",
    "undeclared-assumption": "undeclared assumption: UndeclaredAssumption: Wrong == 1 = 2",
    "unevaluated-assumption": "no model evaluates the assumptions of UnevaluatedAssumption",
    "shadowed-library": 'ShadowedLibrary: tlapm: Error: Operator "Broken" not found',
    "open-instance": "not proved: OpenInstance.tla:",
    "false-assumption": "Assumption line",
}
PROVED = re.compile(r"^\[INFO\]: All (\d+) obligations? proved\.$", re.MULTILINE)
GAP = re.compile(r'^(Omitted|Missing) proof at File "(?:\./)?([^"]+)", line (\d+)', re.MULTILINE)
FAILED = re.compile(r'^File "(?:\./)?([^"]+)", line (\d+), characters [^\n]*:\n'
                    r"\[ERROR\]: Could not prove or check", re.MULTILINE)


class Proofs:
    """The proof modules in `folder`, and the folders of the modules they rest on."""

    def __init__(self, name, folder, libraries):
        self.name, self.folder, self.libraries = name, folder, libraries
        found = sorted(file.stem for file in folder.glob("*.tla"))
        self.models = [name for name in found if name.endswith(MODEL)]
        self.modules = [name for name in found if name not in self.models]


def examples():
    """The proofs of each example that has any."""
    found = []
    for file in sorted(EXAMPLES.rglob(spec_paths.FILE)):
        folder = file.parent / "proof"
        if folder.is_dir():
            found.append(Proofs(str(file.parent.relative_to(EXAMPLES)), folder,
                                proof_records.folders_of(file.parent)[1:]))
    return found


def left_out(found):
    """One sentence for each module in a folder `proof` of the examples that no proofs hold."""
    held = {proofs.folder / f"{name}.tla" for proofs in found
            for name in proofs.modules + proofs.models}
    return [f"{file.relative_to(ROOT)} is not checked: no `proof/` beside a {spec_paths.FILE} "
            "holds it" for file in sorted(EXAMPLES.rglob("*.tla"))
            if "proof" in file.relative_to(EXAMPLES).parts[:-1] and file not in held]


def fixture(case):
    return Proofs(f"fixture {case}", FIXTURES / case, [FIXTURES / "spec"])


def read_modules(proofs, library):
    """The text of each module the proofs reach outside TLAPS's library, by name, and one sentence
    for each module that no folder holds or that cannot be read."""
    waiting = proofs.modules + proofs.models
    problems = [f"{name} is named like a module of TLAPS's library" for name in waiting
                if name in library]
    codes = {name: "" for name in waiting if name in library}
    while waiting:
        name = waiting.pop()
        if name in codes or name in library:
            continue
        file = proof_records.module_file(name, (proofs.folder, *proofs.libraries))
        if file is None:
            problems.append(f"no module {name}")
            codes[name] = ""
            continue
        codes[name], refused = tla_text.module(file.read_text(encoding="utf-8"))
        problems += [f"{name} has {problem}" for problem in refused]
        waiting += tla_text.extended(codes[name]) | tla_text.instantiated(codes[name])
    return codes, problems


def unproved_citations(proofs, codes):
    """One sentence for each theorem a proof module names that only another module states."""
    out = []
    for module in proofs.modules:
        used = tla_text.names(codes[module])
        for name in sorted(set(codes) - set(proofs.modules) - set(proofs.models)):
            out += [f"{module} cites {theorem}, which {name} states without a checked proof"
                    for theorem in sorted(tla_text.theorems(codes[name]) & used)]
    return out


def extending(names, codes):
    """The modules `names` and every module they extend, as far as `codes` holds them."""
    seen, waiting = set(), list(names)
    while waiting:
        name = waiting.pop()
        if name in codes and name not in seen:
            seen.add(name)
            waiting += tla_text.extended(codes[name])
    return seen


def assumption_problems(proofs, codes):
    """One sentence for each difference between the assumptions in force and the listed ones, for
    each module that states one and that no model extends, and for each model whose configuration
    replaces a definition."""
    in_force = {f"{name}: {text}" for name in extending(proofs.modules, codes)
                for text in tla_text.assumptions(codes[name])}
    file = proofs.folder / LIST
    lines = file.read_text(encoding="utf-8").split("\n") if file.is_file() else []
    listed = {" ".join(line.split()) for line in lines if line.strip() and line[0] != "#"}
    out = [f"undeclared assumption: {text}" for text in sorted(in_force - listed)]
    out += [f"{LIST} names what no proof assumes: {text}" for text in sorted(listed - in_force)]
    evaluated = extending(proofs.models, codes)
    out += [f"no model evaluates the assumptions of {name}"
            for name in sorted({text.split(":")[0] for text in in_force} - evaluated)]
    for model in proofs.models:
        config = proofs.folder / f"{model}.cfg"
        if config.is_file() and "<-" in config.read_text(encoding="utf-8"):
            out.append(f"{model}.cfg replaces a definition")
    return out


def refusals(report, folder):
    """One sentence for each step the report of tlapm names as omitted, missing or not proved."""
    found = [(match.group(2), int(match.group(3)), f"{match.group(1)} proof at")
             for match in GAP.finditer(report)]
    found += [(match.group(1), int(match.group(2)), "not proved:")
              for match in FAILED.finditer(report)]
    out = []
    for name, line, what in found:
        file = folder / name
        lines = file.read_text(encoding="utf-8").split("\n") if file.is_file() else []
        text = lines[line - 1].strip() if line <= len(lines) else ""
        out.append(f"{what} {name}:{line}: {text}")
    return out


def prove(tlapm, proofs, module, args):
    """Check one module from an empty cache: its failures, its obligations and the outcome."""
    work = WORK / re.sub(r"\W+", "-", proofs.name) / module
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    command = [tlapm, "--strict", "--prefer-stdlib", "--cache-dir", str(work / "cache"),
               "--threads", "2", "--stretch", str(args.stretch)]
    # tlapm searches its own library last and drops a path equal to it, hence the dot.
    for folder in (f"{library_of(tlapm)}/.", *proofs.libraries):
        command += ["-I", str(folder)]
    with open(work / "tlapm.log", "w") as out:
        outcome = watchdog.run(command + [f"{module}.tla"], args.cap_mb, args.seconds, stdout=out,
                               stderr=subprocess.STDOUT, cwd=proofs.folder)
    report = (work / "tlapm.log").read_text(errors="replace")
    if outcome.ended_by_watchdog():
        return [f"{module}: {outcome.sentence()}"], 0, outcome
    failures = refusals(report, proofs.folder)
    proved = PROVED.findall(report)
    if not failures and (outcome.status != 0 or len(proved) != 1 or "[ERROR]" in report):
        errors = [line for line in report.splitlines() if line.startswith("Error: ")]
        failures.append(f"{module}: tlapm: {errors[0] if errors else outcome.sentence()}; see "
                        f"{(work / 'tlapm.log').relative_to(ROOT)}")
    return failures, int(proved[0]) if len(proved) == 1 else 0, outcome


def evaluate_assumptions(tla_rs, proofs, args):
    """The failures of tla-rs on the models of the proofs' assumptions."""
    out = []
    for model in proofs.models:
        work = WORK / re.sub(r"\W+", "-", proofs.name)
        work.mkdir(parents=True, exist_ok=True)
        command = [tla_rs, f"{model}.tla", "--config", f"{model}.cfg", "--workers", "1"]
        for folder in proofs.libraries:
            command += ["--library", str(folder)]
        log = work / f"{model}.log"
        with open(log, "w") as output:
            outcome = watchdog.run(command, args.cap_mb, 300, stdout=output,
                                   stderr=subprocess.STDOUT, cwd=proofs.folder)
        if outcome.reason != "exit" or outcome.status != 0:
            errors = [line for line in log.read_text(errors="replace").splitlines()
                      if line.startswith("Error: ")]
            out.append(f"tla-rs on {model}: {errors[0] if errors else outcome.sentence()}")
    return out


def check(tools, proofs, args, quiet=False):
    """Every failure of one set of proofs, each naming it, and the obligations proved of each
    module."""
    tlapm, tla_rs, library = tools
    codes, failures = read_modules(proofs, library)
    failures += unproved_citations(proofs, codes) + assumption_problems(proofs, codes)
    failures += evaluate_assumptions(tla_rs, proofs, args)
    obligations = {}
    by_size = sorted(proofs.modules, key=lambda name: -len(codes[name]))
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        runs = {pool.submit(prove, tlapm, proofs, module, args): module for module in by_size}
        for run in concurrent.futures.as_completed(runs):
            failed, proved, outcome = run.result()
            failures += failed
            obligations[runs[run]] = proved
            if not quiet:
                print(f"{'FAIL' if failed else 'ok':4}  {proofs.name}/{runs[run]:18} "
                      f"{proved:5} obligations {outcome.wall_s:7.1f} s {outcome.peak_mb:6.0f} MB",
                      flush=True)
    if not any(obligations.values()):
        failures.append("no obligation proved")
    return [f"{proofs.name}: {line}" for line in failures], obligations


def sources(proofs, library):
    """What the proofs depend on, as their record names it."""
    codes, _ = read_modules(proofs, library)
    reached = set(codes) - set(proofs.modules) - set(proofs.models)
    return proof_records.sources(proofs.folder.parent, reached, ROOT)


def to_prove(found, args):
    """The proofs of `found` that the options ask for; prints why each other one is left out."""
    due = []
    for proofs in found:
        status, problems = proof_records.compare(proofs.folder.parent, ROOT)
        if status == proof_records.CURRENT and not args.all:
            print(f"{proofs.name}: the record is current")
        elif status == proof_records.UNCHECKED and args.recorded:
            print(f"{proofs.name}: no record, left out")
        else:
            due.append(proofs)
            for problem in problems:
                print(f"{proofs.name}: {problem}")
    return due


def prove_and_record(tools, proofs, before, args, writes):
    """The failures of one example's proofs. Without any, and if `writes`, writes the record, unless
    what the proofs depend on differs from `before`, the sources when the gate started."""
    failures, obligations = check(tools, proofs, args)
    if failures or not writes:
        return failures
    after = sources(proofs, tools[2])
    if changed := proof_records.changed(before, after):
        return [f"{proofs.name}: no record: changed while the gate ran: {', '.join(changed)}"]
    file = proof_records.file_of(proofs.folder.parent)
    receipts.write(file, proof_records.text_of(proofs.name, after, obligations, proofs.models))
    print(f"{proofs.name}: wrote {file.relative_to(ROOT)}", flush=True)
    return []


def self_tests(tools, args):
    """The failures of the gate itself: a fixture without its refusal, or a case that the gate, the
    fixtures and the list of refused errors do not all hold."""
    present = {folder.name for folder in FIXTURES.iterdir() if folder.name != "spec"}
    failures = [f"self-test: {problem}"
                for problem in proof_records.case_problems(REFUSALS, present, ROOT)]
    for case in sorted(present & set(REFUSALS)):
        refused, _ = check(tools, fixture(case), args, quiet=True)
        wanted = [line for line in refused if REFUSALS[case] in line]
        if wanted:
            print(f"self-test: refused: {wanted[0]}", flush=True)
        else:
            failures.append(f"self-test: {case} was not refused for `{REFUSALS[case]}` "
                            f"({refused or 'it passed'})")
    return failures


def version_problem(reported):
    """A sentence if `tlapm --version` names another commit than the pinned one, else None."""
    if re.fullmatch(r"[0-9a-f]{7,40}", reported) and TLAPM_REV.startswith(reported):
        return None
    return f"tlapm reports version `{reported}`, the proofs are checked with {TLAPM_REV[:7]}"


def library_of(tlapm):
    """The folder of TLAPS's library, as tlapm's release lays it out."""
    return pathlib.Path(tlapm).resolve().parent.parent / "lib" / "tlapm" / "stdlib"


def find_tools():
    """tlapm, tla-rs and the modules of TLAPS's library; exits if one is missing or differs."""
    named = os.environ.get("TLAPM")
    tlapm = shutil.which(named or "tlapm") or (not named and shutil.which(str(INSTALLED)))
    if not tlapm:
        sys.exit("proof gate: no tlapm; run scripts/install-tlapm.sh, or name it with TLAPM")
    tla_rs = shutil.which(os.environ.get("TLA_RS") or "tla-rs")
    if not tla_rs:
        sys.exit("proof gate: set TLA_RS to the tla-rs binary, or put tla-rs on PATH")
    asked = subprocess.run([tlapm, "--version"], capture_output=True, text=True, timeout=60)
    if problem := version_problem(asked.stdout.strip()):
        sys.exit(f"proof gate: {problem}")
    folder = library_of(tlapm)
    library = {file.stem for file in folder.glob("*.tla")}
    if "TLAPS" not in library:
        sys.exit(f"proof gate: no library of TLAPS in {folder}")
    return os.path.abspath(tlapm), os.path.abspath(tla_rs), library | BUILT_IN


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--print-rev", action="store_true", help="print the pinned commit")
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--all", action="store_true", help="prove every example")
    choice.add_argument("--recorded", action="store_true",
                        help="prove only the examples whose record is not current")
    parser.add_argument("--jobs", type=int, default=min(os.cpu_count() or 1, 8),
                        help="modules checked at once")
    parser.add_argument("--stretch", type=float, default=2, help="factor on the provers' limits")
    parser.add_argument("--cap-mb", type=int, default=6000, help="memory cap of each module")
    parser.add_argument("--seconds", type=float, default=3600, help="time cap of each module")
    args = parser.parse_args()
    if args.print_rev:
        print(TLAPM_REV)
        return
    found = examples()
    due = to_prove(found, args)
    if args.recorded and not due:
        print("proof gate: no record to renew")
        return
    tools = find_tools()
    before = [sources(proofs, tools[2]) for proofs in due]
    print(f"proof gate: {tools[0]} ({TLAPM_REV[:7]}), {args.jobs} modules at once", flush=True)
    failures = self_tests(tools, args)
    sound, strays = not failures, left_out(found)
    failures += strays if found else ["no example has proofs", *strays]
    for proofs, read in zip(due, before):
        # An example with a module that no proofs hold gets no record.
        own = f"{proofs.folder.relative_to(ROOT)}/"
        complete = not any(line.startswith(own) for line in strays)
        failures += prove_and_record(tools, proofs, read, args, sound and complete)
    if failures:
        print(f"\nproof gate failed ({len(failures)}); outputs in {WORK.relative_to(ROOT)}:")
        for line in failures:
            print(f"  {line}")
        sys.exit(1)
    print(f"\nproof gate passed; proved: {', '.join(proofs.name for proofs in due) or 'none'}")


if __name__ == "__main__":
    main()
