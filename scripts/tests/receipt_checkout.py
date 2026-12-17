# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""A small checkout in a temporary folder, with current receipts, for the tests of
scripts/check-receipts.py.

The example `toy` has a committed crate `toy`, a crate `toy_other` that is not committed, a further
model `toy_far` and a proof; the example `plain` has a committed crate and no proof. Two scheduled
rows run `toy`'s models. The folder holds no git repository.
"""
import contextlib
import importlib.util
import io
import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS))
import crate_receipts  # noqa: E402
import proof_records  # noqa: E402
import receipts  # noqa: E402
import scheduled_models  # noqa: E402

spec = importlib.util.spec_from_file_location("check_receipts", SCRIPTS / "check-receipts.py")
check_receipts = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_receipts)

PATHS = "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = .\nout = out\n"
TOY, OTHER, FAR, PLAIN = (f"examples/{path}.md" for path in (
    "toy/out/toy.receipt", "toy/out/toy_other.receipt", "toy/out/toy_far.exploration",
    "plain/out/plain.receipt"))
RECORD, SCHEDULED = "examples/toy/proof/proof.receipt.md", scheduled_models.FILE
CONFIGURATIONS = {TOY: "MCToy", OTHER: "MCOther", FAR: "MCFar", PLAIN: "MCPlain"}
EVERY = {*CONFIGURATIONS, RECORD, SCHEDULED}
SPEC = "examples/toy/spec"
ASSUMPTION = "Toy: Constants == N % 2 = 1"
ROW = "{0}\texamples/toy\t{0}.tla\t{0}.cfg\t-\tpass\t-\t9\t9\t3\t-\tscheduled\tours\tTLC 2.19"
HEADER = "// GENERATED CODE.\n// Content: sha256 {}\n\n"
FILES = {
    "Cargo.toml": 'tla-tools-core = { git = "https://example.org/tla", rev = "aaaa" }\n',
    "scripts/proof-gate.py": 'TLAPM_REV = "bbbb"\n',
    "crates/ultrastate_codegen/src/lib.rs": "// the generator\n",
    "crates/ultrastate_sweep/src/lib.rs": "// a check\n",
    receipts.CHECKS: "crate\tcheck\terror\n",
    receipts.PROOFS: "case\terror\n",
    receipts.GATE: "test\terror\n",
    "conformance/receipts.tsv": "\n".join([
        "file\twrite\tverify\tpush",
        f"{TOY}\treceipt-toy\tverify-receipt-toy\tfails",
        f"{OTHER}\treceipt-other\tverify-receipt-other\treports",
        f"{FAR}\tcheck-far\t-\treports",
        f"{PLAIN}\treceipt-plain\tverify-receipt-plain\tfails",
        f"{SCHEDULED}\tconformance\tconformance-all\treports", ""]),
    "makefile": "".join(f"{target}:\n\t@true\n" for target in (
        "receipt-toy", "verify-receipt-toy", "receipt-other", "verify-receipt-other", "check-far",
        "receipt-plain", "verify-receipt-plain", "conformance", "conformance-all")),
    "conformance/expected.tsv": "\n".join([
        "# a comment",
        "id\tdir\tspec\tconfig\tlibrary\tverdict\tproperty\tdistinct\tgenerated\tdepth\ttrace"
        "\ttier\torigin\treference",
        ROW.format("MCToy"), ROW.format("MCOther"), ""]),
    "examples/toy/config.path": PATHS,
    "examples/toy/spec/Toy.tla":
        "---- MODULE Toy ----\nEXTENDS Naturals, Lib\n\\* a comment\n====\n",
    "examples/toy/spec/lib/Lib.tla": "---- MODULE Lib ----\n====\n",
    "examples/toy/proof/ToyProof.tla": "---- MODULE ToyProof ----\nEXTENDS Toy, TLAPS\n====\n",
    "examples/toy/proof/ToyAssumptions.cfg": "CONSTANT N = 3\n",
    "examples/toy/proof/assumptions.txt": f"# The assumptions.\n\n{ASSUMPTION}\n",
    "examples/plain/config.path": PATHS,
    "examples/plain/spec/Plain.tla": "---- MODULE Plain ----\n====\n",
    **{f"examples/{name}/Cargo.toml": f'[package]\nname = "{name[-5:]}"\n' for name in (
        "toy/out/toy", "toy/out/toy_check", "plain/out/plain", "plain/out/plain_check")},
    **{f"examples/{name}/src/lib.rs": HEADER.format(1) + "pub fn step() {}\n" for name in (
        "toy/out/toy", "toy/out/toy_check", "plain/out/plain", "plain/out/plain_check")},
}
for model, module in (("toy/spec/config/MCToy", "Toy"), ("toy/spec/config/MCOther", "Toy"),
                      ("toy/spec/config/MCFar", "Toy"), ("plain/spec/config/MCPlain", "Plain")):
    FILES[f"examples/{model}.cfg"] = "CONSTANT N = 3\nINVARIANT TypeOK\n"
    FILES[f"examples/{model}.tla"] = f"---- MODULE {model[-7:]} ----\nEXTENDS {module}\n====\n"


class Checkout(unittest.TestCase):
    """A checkout in which every receipt and record is current."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve() / "checkout"
        self.kept = self.root.parent / "kept"
        for name, text in FILES.items():
            self.put(name, text)
        self.write_all()

    def put(self, name, text):
        file = self.root / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def read(self, name):
        return (self.root / name).read_text(encoding="utf-8")

    def append(self, name, text="\\* another comment\n"):
        self.put(name, self.read(name) + text)

    def replace(self, name, old, new):
        self.assertIn(old, self.read(name))
        self.put(name, self.read(name).replace(old, new))

    def write_crate(self, name):
        """Writes the receipt of a crate, as its checks would."""
        file, configuration = self.root / name, f"{CONFIGURATIONS[name]}.cfg"
        found = crate_receipts.checkout(file, configuration, self.root)
        lines = [receipts.line(*key, value or "c" * 64) for key, value in found.items()]
        receipts.write(file, "\n".join(["# Receipt", "", "- Bounds: N = 3, Buggy = FALSE", "",
                                        *lines, "", "## Run", "", "- Threads: 1", ""]))

    def write_record(self):
        example = self.root / "examples/toy"
        found = proof_records.sources(example, ["Toy", "Lib"], self.root)
        receipts.write(self.root / RECORD, proof_records.text_of("toy", found, {"ToyProof": 2}, []))

    def write_scheduled(self, *ids):
        checkout = scheduled_models.Checkout(self.root)
        receipts.write(self.root / SCHEDULED, scheduled_models.text_of(checkout, ids))

    def write_all(self):
        for name in CONFIGURATIONS:
            self.write_crate(name)
        self.write_record()
        self.write_scheduled("MCToy", "MCOther")

    def edit(self, name):
        """Changes the first line of a receipt and leaves its last line as it is."""
        self.put(name, f"# Another title\n{self.read(name)}")

    def seal(self, name, old, new):
        """Changes a receipt and gives it the hash of the changed text."""
        text = self.read(name)
        self.assertIn(old, text)
        receipts.write(self.root / name, text[:text.rindex("Content: ")].replace(old, new))

    def run_script(self, *arguments):
        """The exit status of the script and what it printed on each output."""
        out, errors, status = io.StringIO(), io.StringIO(), 0
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(errors):
            try:
                check_receipts.main(list(map(str, arguments)), self.root)
            except SystemExit as exit_:
                status = exit_.code
        return status, out.getvalue(), errors.getvalue()

    def states(self):
        """The status the script prints for each receipt and record."""
        _, out, _ = self.run_script()
        return {line.split()[1]: line.split()[0] for line in out.splitlines()
                if line and line[0] != " " and line.split()[-1] in EVERY}

    def assert_not_current(self, names, status="stale"):
        self.assertEqual({name: state for name, state in self.states().items()
                          if state != "current"}, dict.fromkeys(names, status))
