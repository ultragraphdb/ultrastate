# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""The receipt of the scheduled models, `conformance/scheduled.receipt.md`: its text, and which
rows have no current entry.

scripts/conformance-gate.py writes it. It names the pinned version of tla-rs and the list of the
errors the gate refuses, and holds an entry for each scheduled row of `conformance/expected.tsv`
whose model passed: a section `## <row id>` that names the row, the configuration and each module
the model reads. An entry is current when all of these have the values the receipt names.

The binary `ultrastate_receipts` (scripts/receipt_binary.py) gives what an entry names and which
entries are current; it runs no tla-rs and no git.
"""
import csv
import re

import receipt_binary
import spec_paths
from receipt_binary import ROOT

FILE = "conformance/scheduled.receipt.md"
TABLE = "conformance/expected.tsv"
GATE = "conformance/refused/gate.txt"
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


class Checkout:
    """What the files of the checkout `root` give the receipt to name: `top`, the named lines above
    the entries; by the id of each scheduled row, in the table's order, its `rows`, and the named
    lines of its entry in `entries`, or why they cannot be told in `unread`. ValueError when the pin
    of tla-rs, the list of refused errors or the table cannot be read."""

    def __init__(self, root=ROOT):
        sections = re.split(r"^## (.+)\n", receipt_binary.output(["names", "scheduled"], root),
                            flags=re.MULTILINE)
        self.top = sections[0].splitlines()
        self.rows = {row["id"]: row for _, row in lines_and_rows(root / TABLE)
                     if row["tier"] == SCHEDULED}
        self.entries, self.unread = {}, {}
        for name, text in zip(sections[1::2], sections[2::2]):
            if text.startswith("! "):
                self.unread[name] = text[2:].strip()
            else:
                self.entries[name] = text.splitlines()


def stale(root=ROOT):
    """The scheduled rows of the checkout `root` without a current entry in its receipt, in the
    table's order: every one of them when the receipt is missing or edited, or when the version of
    tla-rs or the list of refused errors differs. ValueError when the binary cannot tell."""
    return receipt_binary.output(["stale", "--rows"], root).split()


def split(text):
    """The text of a receipt above its entries, and each entry's text by the row's id."""
    parts = ENTRY.split(text)
    return parts[0], dict(zip(parts[1::2], parts[2::2]))


def entry(row, named):
    """The section of one row, whose model passed and which depends on `named`, its named lines."""
    figures = [form.format(f"{int(row[field]):,}" if row[field].isdecimal() else row[field])
               for field, form in FIGURES if row[field] != NOT_RECORDED]
    lines = "\n".join(named)
    return (f"\n## {row['id']}\n\n`{row['spec']}` with `{row['config']}` of `{row['dir']}`: "
            f"{', '.join([row['verdict'], *figures])}. Recorded by {row['reference']}.\n\n"
            f"{lines}\n")


def text_of(checkout, ids):
    """The text of the receipt with an entry for each row of `ids`, in the table's order, without
    the line of its own hash."""
    top = "\n".join(checkout.top)
    held = "".join(entry(checkout.rows[name], checkout.entries[name]) for name in checkout.rows
                   if name in ids)
    return f"{HEAD}\n{top}\n{held}\n"
