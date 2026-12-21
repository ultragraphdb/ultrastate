# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""A small checkout for the tests of scripts/conformance-gate.py and scripts/scheduled_models.py:
the scripts, a table of four models, and a stand-in for tla-rs.

The models: `TCommit`, the fixture's, and `PaxosCommit`, the memory self-test's, are `ci` rows;
`First` and `Second` are `scheduled`. Both extend `Shared`, which `First` finds in its library
folder and `Second`, whose folder holds a `config.path`, in its `lib`.

The stand-in prints the file `<module>.report` of the model's folder, then runs `<module>.hook` if
there is one, and appends each module it is given to the file `calls`. On its first `PaxosCommit` of
a run, that of the self-test, it takes 90 MB.
"""
import os
import pathlib
import subprocess
import sys
import tempfile

import record_text

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SCRIPTS = ("conformance-gate.py", "scheduled_models.py", "receipt_binary.py", "spec_paths.py",
           "watchdog.py")
HEADER = ("id dir spec config library verdict property distinct generated depth trace tier origin "
          "reference").split()
REPORT = """Model checking completed. No error has been found.
{generated} states generated, {distinct} distinct states found, 0 states left on queue.
"""
TLA_RS = """#!/bin/sh
if [ "$1" = --version ]; then echo "tla-rs stand-in"; exit; fi
echo "${{1%.tla}}" >> "{calls}"
cat "${{1%.tla}}.report"
if [ "$1" = PaxosCommit.tla ] && [ "$(grep -c PaxosCommit "{calls}")" = 1 ]; then
    "{python}" -c 'import time; held = b"x" * (90 << 20); time.sleep(0.3)'
fi
if [ -f "${{1%.tla}}.hook" ]; then . "./${{1%.tla}}.hook"; fi
grep -q "No error" "${{1%.tla}}.report"
"""


def module(name, extends=""):
    return f"---- MODULE {name} ----\n{extends}\n====\n"


class GateCheckout:
    """The checkout, in the temporary folder `root`."""

    def __init__(self, case):
        record_text.use_the_binary()
        folder = tempfile.TemporaryDirectory()
        case.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        for name in SCRIPTS:
            self.write(f"scripts/{name}", (ROOT / "scripts" / name).read_text(encoding="utf-8"))
        # A shorter sample than the watchdog's keeps each run of the stand-in short.
        self.replace("scripts/watchdog.py", "SAMPLE_S = 0.2", "SAMPLE_S = 0.01")
        self.write("Cargo.toml", 'tla-tools-eval = { git = "https://x", rev = "aaa111" }\n')
        self.write(".github/workflows/conformance.yml", "  TLA_RS_REV: aaa111\n")
        self.write("conformance/refused/gate.txt",
                   (ROOT / "conformance/refused/gate.txt").read_text(encoding="utf-8"))
        rows = [self.row("TCommit", "conformance/m", "ci", 34),
                self.row("PaxosCommit", "conformance/m", "ci", 50),
                self.row("First", "conformance/m", "scheduled", 11, "conformance/lib"),
                self.row("Second", "examples/second", "scheduled", 12)]
        self.table("conformance/expected.tsv", rows)
        self.table("conformance/fixtures/wrong-count.tsv",
                   [self.row("TCommit", "conformance/m", "ci", 35)])
        for name, count in (("TCommit", 34), ("PaxosCommit", 50), ("First", 11)):
            self.model("conformance/m", name, count, "EXTENDS Shared" if name == "First" else "")
        self.write("conformance/lib/Shared.tla", module("Shared"))
        self.write("examples/second/config.path",
                   "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n")
        self.model("examples/second/spec/config", "Second", 12, "EXTENDS Naturals, Shared")
        self.write("examples/second/spec/lib/Shared.tla", module("Shared"))
        self.write("calls", "")
        self.write("tla-rs", TLA_RS.format(calls=self.root / "calls", python=sys.executable))
        (self.root / "tla-rs").chmod(0o755)
        self.receipt = self.root / "conformance/scheduled.receipt.md"

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def replace(self, path, old, new):
        text = (self.root / path).read_text(encoding="utf-8")
        if text.count(old) != 1:
            raise ValueError(f"{path} holds `{old}` {text.count(old)} times")
        self.write(path, text.replace(old, new))

    def model(self, folder, name, count, extends):
        self.write(f"{folder}/{name}.tla", module(name, extends))
        self.write(f"{folder}/{name}.cfg", "SPECIFICATION Spec\n")
        self.write(f"{folder}/{name}.report", REPORT.format(distinct=count, generated=2 * count))

    @staticmethod
    def row(name, folder, tier, count, library="-"):
        return "\t".join([name, folder, f"{name}.tla", f"{name}.cfg", library, "pass", "-",
                          str(count), str(2 * count), "-", "-", tier, "here", "TLC"])

    def table(self, path, rows):
        self.write(path, "# A comment.\n" + "\n".join(["\t".join(HEADER), *rows]) + "\n")

    def gate(self, *args):
        """The exit code and the output of the gate on `args`, and the models it gave tla-rs after
        its self-tests."""
        self.write("calls", "")
        run = subprocess.run([sys.executable, self.root / "scripts/conformance-gate.py", *args],
                             env={**os.environ, "TLA_RS": str(self.root / "tla-rs")},
                             capture_output=True, text=True, check=False)
        calls = (self.root / "calls").read_text(encoding="utf-8").split()
        return run.returncode, run.stdout + run.stderr, calls[2:]

    def entries(self):
        """The ids of the rows with an entry in the receipt; None without a receipt."""
        if not self.receipt.is_file():
            return None
        lines = self.receipt.read_text(encoding="utf-8").split("\n")
        return [line[3:] for line in lines if line.startswith("## ")]
