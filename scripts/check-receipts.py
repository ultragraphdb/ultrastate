#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Compare every receipt and proof record of the repository with the files in the checkout.

    scripts/check-receipts.py [--adopt FOLDER] [--targets stale|all|proofs] [--root DIR]

`conformance/receipts.tsv` lists the receipts of the generated crates, the files of the further
models explored and the receipt of the conformance gate's scheduled models. The records of the
proofs, `proof/proof.receipt.md`, are found in the examples. The binary `ultrastate_receipts`
(scripts/receipt_binary.py) reads files, hashes them and compares text. It runs no check and reads
no git history.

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

`--root` compares the records of another repository, with its own list and refused lists.
"""
import argparse
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import receipt_binary  # noqa: E402


def main(arguments=None, root=ROOT):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--adopt", type=pathlib.Path, metavar="FOLDER",
                        help="first take over the better receipts of this folder")
    parser.add_argument("--targets", choices=("stale", "all", "proofs"),
                        help="print the make targets to run, as JSON")
    parser.add_argument("--root", type=pathlib.Path, default=root,
                        help="the repository's root, UltraState's by default")
    args = parser.parse_args(arguments)
    if args.adopt:
        adopted = receipt_binary.run(["adopt", args.adopt.resolve()], args.root)
        if adopted.returncode:
            sys.exit(adopted.returncode)
    command = ["stale", "--targets", args.targets] if args.targets else ["check"]
    sys.exit(receipt_binary.run(command, args.root).returncode)


if __name__ == "__main__":
    main()
