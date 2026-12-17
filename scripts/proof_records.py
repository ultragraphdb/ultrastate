# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The record of an example's checked proofs, `proof/proof.receipt.md`: its text, which
scripts/proof-gate.py writes after the proofs pass, and whether it is current.

    compare(example, root)    the status of the record, and one sentence for each problem
    file_of(example)          the record's file, present or not

`example` is the folder that holds `config.path`, `root` the checkout with the pins and the list of
refused errors. Both functions read files alone and need neither tlapm nor tla-rs.

A record is current when its text has the hash its last line holds, every file and version it names
is that of the checkout, and it names each file of `proof/` that FILES describes. The modules of
the specification it names are those the proofs reach outside `proof/` and TLAPS's own library.
"""
import pathlib

import receipts
import spec_paths

# What compare answers: no `proof/`, a `proof/` without a record, and the states of a record.
NONE, UNCHECKED, CURRENT, EDITED, STALE = "none", "unchecked", "current", "edited", "stale"
RECORD = "proof.receipt.md"
# The list of the assumptions, and the other files of `proof/` that the gate reads.
LIST, FILES = "assumptions.txt", (".tla", ".cfg")


def file_of(example):
    """The file of the example's record, whether or not it exists."""
    return pathlib.Path(example) / "proof" / RECORD


def folders_of(example):
    """The folders that hold the modules of the example's proofs, in the order tlapm searches them;
    ValueError when `config.path` cannot be read."""
    paths = spec_paths.read(example)
    return [pathlib.Path(example) / "proof", paths["spec"], paths["lib"]]


def module_file(name, folders):
    """The file of the module `name` in the first of `folders` that holds it; None without any.
    Like tlapm, it looks in each folder itself and not below it."""
    files = (pathlib.Path(folder) / f"{name}.tla" for folder in folders)
    return next((file for file in files if file.is_file()), None)


def proof_files(example):
    """The path in `proof/` of each file there that a record names, in order."""
    folder = pathlib.Path(example) / "proof"
    found = [file.relative_to(folder).as_posix() for file in folder.rglob("*") if file.is_file()]
    return sorted(name for name in found if name == LIST or name.endswith(FILES))


def dependencies(example, modules=()):
    """The kind and name of each thing a record names, in order, where the proofs reach the
    `modules` of the specification."""
    return [*((receipts.PROOF, name) for name in proof_files(example)),
            *((receipts.MODULE, f"{name}.tla") for name in sorted(modules)),
            (receipts.VERSION, "tlapm"), (receipts.VERSION, "tla-rs"),
            (receipts.ERRORS, receipts.PROOFS)]


def checkout(example, root):
    """The function that gives the value of a kind and a name in the checkout, None for a thing the
    checkout lacks; ValueError when `config.path` or a pin cannot be read."""
    folders = folders_of(example)
    versions = {"tlapm": receipts.tlapm_pin(root), "tla-rs": receipts.tla_rs_pin(root)}

    def current(kind, name):
        if kind == receipts.VERSION:
            return versions.get(name)
        file = None
        if kind == receipts.PROOF:
            file = folders[0] / name
        elif kind == receipts.MODULE:
            file = module_file(name.removesuffix(".tla"), folders)
        elif (kind, name) == (receipts.ERRORS, receipts.PROOFS):
            file = pathlib.Path(root) / name
        return receipts.sha256_of(file) if file else None
    return current


def compare(example, root=receipts.ROOT):
    """The status of the example's record and one sentence for each problem: "none" without a
    `proof/`, "unchecked" without a record, "edited" when its text does not have its own hash,
    "stale" when the checkout differs from what it names, else "current"."""
    if not (pathlib.Path(example) / "proof").is_dir():
        return NONE, []
    if not file_of(example).is_file():
        return UNCHECKED, []
    # The bytes as they are: reading as text would hide a changed line break.
    text = file_of(example).read_bytes().decode("utf-8", errors="replace")
    if problem := receipts.edited(text):
        return EDITED, [f"{RECORD} was edited: {problem}"]
    try:
        problems = receipts.differences(text, checkout(example, root))
    except ValueError as error:
        return STALE, [str(error)]
    names = {(kind, name) for kind, name, _ in receipts.named(text)}
    problems += [f"{kind} `{name}` is not named in the record"
                 for kind, name in dependencies(example) if (kind, name) not in names]
    return (STALE if problems else CURRENT), problems


def sources(example, modules, root=receipts.ROOT):
    """What the example's proofs depend on, as kind, name and value of the checkout, where the
    proofs reach the `modules` of the specification. The value of a missing file is None."""
    current = checkout(example, root)
    return [(kind, name, current(kind, name)) for kind, name in dependencies(example, modules)]


def changed(before, after):
    """The kind and name of each thing that two results of `sources` do not both give alike."""
    return sorted({f"{kind} `{name}`" for kind, name, _ in set(before) ^ set(after)})


def text_of(name, found, proved, models):
    """The text of a record above its own hash: for the example `name`, the sources `found`, the
    number of obligations `proved` of each module, and the `models` of the assumptions."""
    evaluated = (f"`tla-rs` evaluated each assumption in `{LIST}` to true, in "
                 f"{', '.join(f'`{model}`' for model in sorted(models))}." if models else
                 "The proofs rest on no assumption.")
    return "\n".join([
        f"# Proof record of `{name}`",
        "",
        "Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` "
        "compares it with the checkout.",
        "",
        "## Proved",
        "",
        f"`tlapm` proved every obligation of each module, from an empty cache. {evaluated}",
        "",
        "| Module | Obligations |",
        "|---|---:|",
        *(f"| `{module}` | {proved[module]:,} |" for module in sorted(proved)),
        f"| Total | {sum(proved.values()):,} |",
        "",
        "## Sources",
        "",
        *(receipts.line(*source) for source in found),
        "",
        "The `tla-rs` version is the one the repository pins, not a reading of the binary that "
        "ran. The gate refuses a `tlapm` that reports another version than the one above.",
        ""])


def case_problems(cases, folders, root=receipts.ROOT):
    """One sentence for each case that is not in all three: the `cases` the gate refuses, the
    `folders` of the fixtures, and the list of refused errors; and for each line of the list that is
    not a case and its error, or repeats a case."""
    try:
        lines = receipts.refused(receipts.PROOFS, root)
    except FileNotFoundError:
        return [f"no {receipts.PROOFS}"]
    out = [f"{receipts.PROOFS}: `{' '.join(fields)}` is not a case and its error, tab-separated"
           for fields in lines if len(fields) != 2 or not all(map(str.strip, fields))]
    listed = [fields[0] for fields in lines]
    out += [f"{receipts.PROOFS} names {case} more than once"
            for case in sorted(set(listed)) if listed.count(case) > 1]
    places = {"the gate's REFUSALS": set(cases), "the fixtures": set(folders),
              receipts.PROOFS: set(listed)}
    out += [f"{case} is not in {place}" for case in sorted(set().union(*places.values()))
            for place, held in places.items() if case not in held]
    return out
