# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The receipt of the scheduled models, `conformance/scheduled.receipt.md`: its text, and whether it
is current.

scripts/conformance-gate.py writes it. It names the pinned version of tla-rs and the list of the
errors the gate refuses, and holds an entry for each scheduled row of `conformance/expected.tsv`
whose model passed: a section `## <row id>` that names the row, the configuration and each module
the model reads. An entry is current when all of these have the values the receipt names.

`compare` only reads files: it runs no tla-rs and no git.
"""
import csv
import re

import receipts
import spec_paths
from receipts import ROOT

FILE = "conformance/scheduled.receipt.md"
TABLE = "conformance/expected.tsv"
NOT_RECORDED = "-"
SCHEDULED = "scheduled"
ENTRY = re.compile(r"^## (.+)$", re.MULTILINE)
# How an entry states each figure of its row.
FIGURES = (("property", "{}"), ("distinct", "{} distinct states"), ("generated", "{} generated"),
           ("depth", "depth {}"), ("trace", "a counterexample of {} states"))
HEAD = """\
# Receipt of the scheduled models

Written by `scripts/conformance-gate.py`. Each section below is a scheduled row of
`conformance/expected.tsv` whose model `tla-rs` checked with the figures TLC recorded.

An entry is current while the row, the configuration, each module the model reads, the version of
`tla-rs` and the list of the errors the gate refuses have the values named here.
`scripts/conformance-gate.py` checks the scheduled rows without a current entry, and with `--all`
every row.

The version of `tla-rs` is the one `Cargo.toml` pins. The gate does not read it from the binary it
runs, which names no commit.
"""


def load(path):
    """The rows of a results table, as dicts keyed by its header."""
    return [row for _, row in lines_and_rows(path)]


def lines_and_rows(path):
    """Each row of a results table: its line without the line break, and the dict of its fields,
    keyed by the header. Lines that start with `#` and blank lines are skipped."""
    lines = [line for line in path.read_text(encoding="utf-8").split("\n")
             if line and not line.startswith("#")]
    return list(zip(lines[1:], csv.DictReader(lines, delimiter="\t", quoting=csv.QUOTE_NONE)))


def folders(row, root=ROOT):
    """The folder of the row's model, and the folders its modules resolve from besides. A row whose
    folder holds a `config.path` takes them from that file."""
    folder = root / row["dir"]
    if (folder / spec_paths.FILE).is_file():
        paths = spec_paths.read(folder)
        return paths["config"], [paths["spec"], paths["lib"]]
    library = row["library"]
    return folder, [] if library == NOT_RECORDED else [root / library]


def named_by(line, row, root):
    """What the entry of `row`, which `line` holds, names: each kind, name and value. ValueError
    when a file of the model is missing."""
    model, libraries = folders(row, root)
    config, spec = model / row["config"], model / row["spec"]
    for file in (config, spec):
        if not file.is_file():
            raise ValueError(f"no file {file.relative_to(root)}")
    modules = receipts.modules(spec, [model, *libraries]).values()
    return [(receipts.ROW, row["id"], receipts.sha256(line)),
            (receipts.CONFIGURATION, config.name, receipts.sha256_of(config)),
            *((receipts.MODULE, file.name, receipts.sha256_of(file)) for file in modules)]


class Checkout:
    """What the files of the checkout `root` give the receipt to name: `top`, above the entries;
    by the id of each scheduled row, in the table's order, its `rows`, and what its entry names in
    `entries`, or why that cannot be told in `unread`."""

    def __init__(self, root=ROOT):
        self.top = [(receipts.VERSION, "tla-rs", receipts.tla_rs_pin(root)),
                    (receipts.ERRORS, receipts.GATE, receipts.sha256_of(root / receipts.GATE))]
        self.rows, self.entries, self.unread = {}, {}, {}
        for line, row in lines_and_rows(root / TABLE):
            if row["tier"] != SCHEDULED:
                continue
            self.rows[row["id"]] = row
            try:
                self.entries[row["id"]] = named_by(line, row, root)
            except (OSError, ValueError) as error:
                self.unread[row["id"]] = str(error)


def split(text):
    """The text of a receipt above its entries, and each entry's text by the row's id."""
    parts = ENTRY.split(text)
    return parts[0], dict(zip(parts[1::2], parts[2::2]))


def problems_of(where, text, now):
    """One sentence for each difference between what `text`, the part `where` of a receipt, names
    and `now`, what the checkout gives it to name; none when they are equal."""
    if receipts.named(text) == now:
        return []
    values = {(kind, name): value for kind, name, value in now}
    found = receipts.differences(text, lambda kind, name: values.get((kind, name)))
    named = {(kind, name) for kind, name, _ in receipts.named(text)}
    found += [f"{kind} `{name}` is not named" for kind, name, _ in now if (kind, name) not in named]
    return [f"{where}{problem}" for problem in found or ["what it names is in another order"]]


def compare(root=ROOT, checkout=None):
    """Whether the receipt of the checkout `root` is current: `(status, problems, stale_ids)`.

    The status is "missing", "edited" when its last line does not hold the hash of its text,
    "stale", or "current". The problems are sentences. `stale_ids` are the scheduled rows without a
    current entry, in the table's order: every one of them when the receipt is missing or edited, or
    when the version of tla-rs or the list of refused errors differs. A receipt with an entry for a
    row that is not scheduled is stale too. `checkout` is `Checkout(root)` where the caller holds
    it."""
    checkout = checkout or Checkout(root)
    every = list(checkout.rows)
    file = root / FILE
    if not file.is_file():
        return "missing", [f"{FILE} does not exist"], every
    # The bytes as they are: reading as text would hide a changed line break.
    text = file.read_bytes().decode("utf-8", errors="replace")
    if why := receipts.edited(text):
        return "edited", [f"{FILE} was edited: {why}"], every
    top, entries = split(text)
    problems = problems_of("", top, checkout.top)
    stale = set(every) if problems else set()
    for name in every:
        if name in checkout.unread:
            found = [f"{name}: {checkout.unread[name]}"]
        elif name not in entries:
            found = [f"{name}: no entry"]
        else:
            found = problems_of(f"{name}: ", entries[name], checkout.entries[name])
        if found:
            stale.add(name)
            problems += found
    problems += [f"{name}: an entry, but no scheduled row" for name in entries
                 if name not in checkout.rows]
    return ("stale" if problems else "current"), problems, [n for n in every if n in stale]


def entry(row, named):
    """The section of one row, whose model passed and which depends on `named`."""
    figures = [form.format(f"{int(row[field]):,}" if row[field].isdecimal() else row[field])
               for field, form in FIGURES if row[field] != NOT_RECORDED]
    lines = "\n".join(receipts.line(*thing) for thing in named)
    return (f"\n## {row['id']}\n\n`{row['spec']}` with `{row['config']}` of `{row['dir']}`: "
            f"{', '.join([row['verdict'], *figures])}. Recorded by {row['reference']}.\n\n"
            f"{lines}\n")


def text_of(checkout, ids):
    """The text of the receipt with an entry for each row of `ids`, in the table's order, without
    the line of its own hash."""
    top = "\n".join(receipts.line(*thing) for thing in checkout.top)
    held = "".join(entry(checkout.rows[name], checkout.entries[name]) for name in checkout.rows
                   if name in ids)
    return f"{HEAD}\n{top}\n{held}\n"
