# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Whether the receipt or the exploration file of a generated crate is current, and whether the
proof of its example covers the crate.

    compare(file, root)        the status of `out/<name>.receipt.md` or `out/<name>.exploration.md`,
                               and one sentence for each problem
    proof_of(file, status, record, status_of_record)
                               why the crate is not proved, None if it is

`root` is the checkout. The functions read files alone: they build and check nothing.

A receipt is current when its text has the hash its last line holds, every thing it names has the
value of the checkout, and it names its configuration, each module the model reaches, its core, the
version of tla-rs and the list of refused errors. A core that is not committed is not compared.
"""
import pathlib
import re

import proof_records
import receipts
import spec_paths

MISSING, CURRENT, EDITED, STALE = "missing", "current", "edited", "stale"
KINDS = (".receipt.md", ".exploration.md")
BOUNDS = re.compile(r"^- Bounds: (.+)$", re.MULTILINE)


def text_of(file):
    """The text of the file with its line breaks as they are."""
    return pathlib.Path(file).read_bytes().decode("utf-8", errors="replace")


def crate_of(file):
    """The folder of the crate that the receipt `file` describes, present or not."""
    file = pathlib.Path(file)
    return file.parent / file.name[:-len("".join(file.suffixes[-2:]))]


def committed(file):
    """Whether the checkout holds the crate that the receipt `file` describes."""
    return (crate_of(file) / "Cargo.toml").is_file()


def checkout(file, configuration, root):
    """The value in the checkout of each kind and name that the receipt `file` of a model with this
    `configuration` must name; None for a thing the checkout lacks. ValueError when a module, the
    pin or `config.path` cannot be read."""
    paths = spec_paths.find(file)
    if paths is None:
        raise ValueError(f"no {spec_paths.FILE} at or above it")
    config = paths["config"] / configuration
    model = config.with_suffix(".tla")
    if not model.is_file():
        raise ValueError(f"no module {model.name} in {spec_paths.FILE}'s folder `config`")
    found = {(receipts.CONFIGURATION, configuration): receipts.sha256_of(config)}
    for module, source in receipts.modules(model, receipts.library_of(paths)).items():
        found[receipts.MODULE, f"{module}.tla"] = receipts.sha256_of(source)
    crate = crate_of(file)
    found[receipts.CORE, crate.name] = receipts.core_sha256(crate)
    found[receipts.VERSION, "tla-rs"] = receipts.tla_rs_pin(root)
    found[receipts.ERRORS, receipts.CHECKS] = receipts.sha256_of(root / receipts.CHECKS)
    return found


def compare(file, root=receipts.ROOT):
    """The status of the receipt `file` and one sentence for each problem: "missing" without the
    file, "edited" when its text does not have its own hash, whatever else it names, "stale" when
    the checkout differs from what it names, else "current"."""
    if not file.is_file():
        return MISSING, []
    text = text_of(file)
    if problem := receipts.edited(text):
        return EDITED, [f"it was edited: {problem}"]
    values = {(kind, name): value for kind, name, value in receipts.named(text)}
    configurations = sorted(name for kind, name in values if kind == receipts.CONFIGURATION)
    if len(configurations) != 1:
        return STALE, [f"it names {len(configurations)} configurations, not one"]
    try:
        found = checkout(file, configurations[0], root)
    except ValueError as error:
        return STALE, [str(error)]
    problems = [f"it names no {kind} `{name}`" for kind, name in found
                if (kind, name) not in values]
    problems += [f"it names {kind} `{name}`, on which the crate does not rest"
                 for kind, name in values if (kind, name) not in found]
    if not committed(file):
        # Without the crate, the value the receipt names stands for that of the checkout.
        core = receipts.CORE, crate_of(file).name
        found[core] = values.get(core)
    problems += receipts.differences(text, lambda kind, name:
                                     found.get((kind, name), values[kind, name]))
    return (STALE if problems else CURRENT), problems


def constants(file):
    """The constants of the crate, as its receipt gives them; None without them."""
    match = BOUNDS.search(text_of(file))
    return match[1] if match else None


def proof_of(file, status, record, status_of_record):
    """Why the crate of the receipt `file` is not proved, as a sentence; None if it is: the receipt
    and the proof's `record` are both current and name the same SHA-256 for each module of the
    specification that both name."""
    if status_of_record == proof_records.NONE:
        return "no proof"
    if status_of_record == proof_records.UNCHECKED:
        return "proof not checked: it has no record"
    if status_of_record != CURRENT:
        return f"not proved: the proof's record is {status_of_record}"
    if status != CURRENT:
        return f"not proved: the receipt is {status}"
    if constants(file) is None:
        return "not proved: the receipt names no constants"
    ours, theirs = ({name: value for kind, name, value in receipts.named(text_of(each))
                     if kind == receipts.MODULE} for each in (file, record))
    shared = sorted(ours.keys() & theirs.keys())
    if not shared:
        return "not proved: the receipt and the proof's record name no module in common"
    others = [name for name in shared if ours[name] != theirs[name]]
    return f"not proved: the proof rests on another {', '.join(others)}" if others else None
