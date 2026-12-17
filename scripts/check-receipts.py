#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Compare every receipt and proof record of the repository with the files in the checkout.

    scripts/check-receipts.py [--adopt FOLDER] [--targets stale|all|proofs]

`conformance/receipts.tsv` lists the receipts of the generated crates, the files of the further
models explored and the receipt of the conformance gate's scheduled models. The records of the
proofs, `proof/proof.receipt.md`, are found in the examples. The script reads files, hashes them
and compares text. It runs no check, builds nothing and reads no git history.

For each receipt it prints whether it is current, edited, stale or missing, what differs and the
make target that writes it again. Below the receipt of a crate it prints whether the proof of the
example covers the crate; where it does, the crate's constants and the proof's assumptions, which
the reader compares. It exits 1 when

- a receipt or a record was edited: its last line does not hold the hash of its text;
- a receipt that the list marks `fails`, that of a committed crate, is stale or missing;
- the record of a proof is stale;
- the list leaves out a receipt or a committed crate, or marks one wrongly.

Any other receipt that is stale or missing, and a proof without a record, is only reported.

`--targets` prints one line of JSON instead, a list of {"name", "target", "file"} for the matrix of
a workflow, and exits 0 if it could compare:

- `stale`: the writing target of each receipt that is not current;
- `all`: every receipt, by its verifying target where it is current and has one, else by its
  writing target; the gate's always by `conformance-all`, which checks every model and writes it;
- `proofs`: each proof record that is edited or stale.

`--adopt` first copies receipts and records from FOLDER, which holds them at their paths in the
checkout, over those of the checkout: each one that is current where the checkout's is not, and a
receipt of the scheduled models also when it has fewer stale rows. FOLDER need not exist.
"""
import argparse
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import crate_receipts  # noqa: E402
import proof_records  # noqa: E402
import receipts  # noqa: E402
import scheduled_models  # noqa: E402
import spec_paths  # noqa: E402
from crate_receipts import CURRENT, EDITED, STALE  # noqa: E402

LIST = "conformance/receipts.tsv"
COLUMNS = ["file", "write", "verify", "push"]
NO_TARGET, FAILS, REPORTS = "-", "fails", "reports"
PROVE = "check-proofs"


class Row:
    """A line of the list: the receipt's path from the root, the make targets that write and verify
    it, and whether a push fails on a stale one."""

    def __init__(self, file, write, verify, push):
        self.file, self.write, self.verify, self.fails = file, write, verify, push == FAILS
        self.name = pathlib.PurePosixPath(file).name.removesuffix(".md")
        self.scheduled = file == scheduled_models.FILE

    def compare(self, root):
        """The status of the receipt, its problems, and how many rows of the gate lack an entry."""
        if self.scheduled:
            status, problems, stale = scheduled_models.compare(root)
            return status, problems, len(stale)
        return *crate_receipts.compare(root / self.file, root), 0


def read_list(root):
    """The rows of the list; ValueError for a line that is malformed, repeats a file or a name, or
    names a make target that the makefile lacks."""
    lines = [line.split("\t") for line in (root / LIST).read_text(encoding="utf-8").splitlines()]
    if not lines or lines[0] != COLUMNS:
        raise ValueError(f"{LIST}: the first line does not name the columns {', '.join(COLUMNS)}")
    targets = set(re.findall(r"^([\w-]+):", (root / "makefile").read_text(encoding="utf-8"),
                             re.MULTILINE))
    rows, names = [], set()
    for fields in lines[1:]:
        if len(fields) != len(COLUMNS) or fields[3] not in (FAILS, REPORTS):
            raise ValueError(f"{LIST}: `{' '.join(fields)}` is not a file, two make targets and "
                             f"`{FAILS}` or `{REPORTS}`")
        row = Row(*fields)
        if not row.scheduled and not row.file.endswith(crate_receipts.KINDS):
            raise ValueError(f"{LIST}: {row.file} is no receipt")
        if row.name in names:
            raise ValueError(f"{LIST}: {row.name} is listed twice")
        for target in [row.write] + [row.verify] * (row.verify != NO_TARGET):
            if target not in targets:
                raise ValueError(f"{LIST}: {row.file}: the makefile has no target `{target}`")
        names.add(row.name)
        rows.append(row)
    return rows


def examples(root):
    """The folder of each example, which holds its `config.path`."""
    return sorted(file.parent for file in (root / "examples").rglob(spec_paths.FILE))


def list_problems(rows, found, root):
    """One sentence for each receipt and each committed crate of the examples `found` that the list
    leaves out, and for each row that marks a committed crate as `reports`, or another one as
    `fails`."""
    listed = {root / row.file for row in rows}
    known = listed | {proof_records.file_of(example) for example in found}
    out = [f"{file.relative_to(root)} is not in {LIST}"
           for kind in crate_receipts.KINDS
           for file in sorted((root / "examples").rglob(f"*{kind}")) if file not in known]
    for example in found:
        for manifest in sorted(spec_paths.read(example)["out"].glob("*/Cargo.toml")):
            crate = manifest.parent
            if not crate.name.endswith("_check") and \
                    crate.with_name(f"{crate.name}{crate_receipts.KINDS[0]}") not in listed:
                out.append(f"the crate {crate.relative_to(root)} has no receipt in {LIST}")
    for row in rows:
        committed = not row.scheduled and crate_receipts.committed(root / row.file)
        if committed != row.fails:
            out.append(f"{LIST} marks {row.file} `{FAILS if row.fails else REPORTS}`, but its "
                       f"crate is {'' if committed else 'not '}committed")
    return out


def adopt(folder, rows, found, root):
    """Copies from `folder` each receipt and record that is better than that of the checkout, and
    names it on the standard error."""
    ours = [(row.file, row.scheduled, lambda row=row: row.compare(root)) for row in rows]
    ours += [(proof_records.file_of(example).relative_to(root).as_posix(), False,
              lambda example=example: (*proof_records.compare(example, root), 0))
             for example in found if (example / "proof").is_dir()]
    for name, scheduled, compare in ours:
        kept, file = folder / name, root / name
        if not kept.is_file():
            continue
        status, _, stale = compare()
        if status == CURRENT:
            continue
        # The comparison reads the checkout, so the file takes its place there and leaves it again
        # unless it is better.
        former = file.read_bytes() if file.is_file() else None
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(kept.read_bytes())
        status, _, fewer = compare()
        if status == CURRENT or (scheduled and fewer < stale):
            print(f"adopted {name}, {status}", file=sys.stderr)
        elif former is None:
            file.unlink()
        else:
            file.write_bytes(former)


def targets(which, rows, found, root):
    """The entries of a workflow's matrix."""
    if which == "proofs":
        records = [proof_records.file_of(example).relative_to(root) for example in found
                   if proof_records.compare(example, root)[0] in (EDITED, STALE)]
        return [{"name": "-".join(file.parts[1:-2]), "target": PROVE, "file": file.as_posix()}
                for file in records]
    out = []
    for row in rows:
        current = row.compare(root)[0] == CURRENT
        if which == "all" or not current:
            # The gate's target for every model also writes its receipt.
            verify = row.verify != NO_TARGET and (current or which == "all" and row.scheduled)
            out.append({"name": row.name, "target": row.verify if verify else row.write,
                        "file": row.file})
    return out


def entry(status, name, lines):
    """Prints the status and the name of a file, and the `lines` below it."""
    print("\n".join([f"{status:9}  {name}", *(f"{'':11}{line}" for line in lines)]))


def assumptions(example):
    """The assumptions that the proofs of the example rest on, as its list gives them."""
    file = example / "proof" / proof_records.LIST
    lines = file.read_text(encoding="utf-8").splitlines() if file.is_file() else []
    return [line for line in lines if line.strip() and line[0] != "#"] or ["none"]


def proof_lines(file, status, example, status_of_record):
    """What the proof of the example says of the crate of the receipt `file`."""
    record = proof_records.file_of(example)
    if why := crate_receipts.proof_of(file, status, record, status_of_record):
        return [why]
    return ["proved, if the constants meet the assumptions of the proof:",
            f"  constants:   {crate_receipts.constants(file)}",
            *(f"  assumption:  {line}" for line in assumptions(example))]


def advice(row, status, problems, committed):
    """How to make a receipt current again."""
    out = []
    if committed and any(not problem.startswith(f"{receipts.CORE} ") for problem in problems):
        out = ["first generate its crate again, with the command in the header of its src/lib.rs"]
    again = {EDITED: "restore it, or write it again", STALE: "write it again"}
    return out + [f"{again.get(status, 'write it')}: make {row.write}"]


def report(rows, found, root):
    """Prints the state of every receipt and proof, and returns one sentence for each failure."""
    failures = list_problems(rows, found, root)
    records = {example: proof_records.compare(example, root) for example in found}
    count = 0
    for row in rows:
        file = root / row.file
        status, problems, _ = row.compare(root)
        committed = not row.scheduled and crate_receipts.committed(file)
        lines = list(problems)
        if not committed and not row.scheduled:
            lines.append("its core is not committed, and not compared")
        if status == CURRENT:
            count += 1
        else:
            lines += advice(row, status, problems if status == STALE else [], committed)
            if status == EDITED or row.fails:
                failures.append(f"{row.file} is {status}: make {row.write}")
        example = next((each for each in found if each in file.parents), None)
        if example and file.name.endswith(crate_receipts.KINDS[0]):
            lines += proof_lines(file, status, example, records[example][0])
        entry(status, row.file, lines)
    print()
    for example, (status, problems) in records.items():
        name = proof_records.file_of(example).relative_to(root)
        if status == proof_records.NONE:
            entry("no proof", example.relative_to(root), [])
        elif status == proof_records.UNCHECKED:
            entry(status, name, [f"proof not checked; write its first record: make {PROVE}"])
        elif status == CURRENT:
            entry(status, name, [])
        else:
            entry(status, name, [*problems, f"check the proof again: make {PROVE}"])
            failures.append(f"{name} is {status}: make {PROVE}")
    print(f"\n{count} of {len(rows)} receipts are current")
    return failures


def main(arguments=None, root=ROOT):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--adopt", type=pathlib.Path, metavar="FOLDER",
                        help="first take over the better receipts of this folder")
    parser.add_argument("--targets", choices=("stale", "all", "proofs"),
                        help="print the make targets to run, as JSON")
    args = parser.parse_args(arguments)
    root = root.resolve()
    try:
        rows, found = read_list(root), examples(root)
        if args.adopt:
            adopt(args.adopt, rows, found, root)
        if args.targets:
            print(json.dumps(targets(args.targets, rows, found, root)))
            return
        failures = report(rows, found, root)
    except (OSError, ValueError) as error:
        sys.exit(f"check-receipts: {error}")
    if failures:
        print("\n".join([f"\ncheck-receipts failed ({len(failures)}):",
                         *(f"  {line}" for line in failures)]))
        sys.exit(1)


if __name__ == "__main__":
    main()
