# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/check-generated.py: on the committed crates without a generator, and in a small
checkout with a stand-in for one:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import hashlib
import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def check(*folders, generator=None):
    """The exit code and the output of a run on `folders`, which regenerates with `generator`, or
    nothing without one."""
    env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
    if generator:
        env["ULTRASTATE_GENERATOR"] = str(generator)
    run = subprocess.run([sys.executable, ROOT / "scripts/check-generated.py", *folders],
                         env=env, capture_output=True, text=True)
    return run.returncode, run.stdout


class Folders(unittest.TestCase):
    """The crates a run checks."""

    def test_every_crate_without_a_folder(self):
        code, out = check()
        self.assertEqual(code, 0, out)
        for name in ("paxos_single", "paxos_single_check", "paxos_multi", "paxos_multi_check"):
            self.assertIn(f"/out/{name}: ", out)

    def test_only_the_crates_below_a_folder(self):
        code, out = check("examples/paxos/paxos_single")
        self.assertEqual(code, 0, out)
        self.assertIn("/out/paxos_single: ", out)
        self.assertIn("/out/paxos_single_check: ", out)
        self.assertNotIn("paxos_multi", out)

    def test_a_folder_without_a_generated_crate_fails(self):
        code, out = check("examples/paxos/paxos_single", "examples/paxos/paxos_sing")
        self.assertEqual(code, 1, out)
        self.assertIn("no generated crates under examples/paxos/paxos_sing\n", out)

    def test_one_crate_of_a_command_that_writes_two(self):
        out_folder = ROOT / "examples/paxos/paxos_single/out"
        with tempfile.TemporaryDirectory() as tmp:
            generator = pathlib.Path(tmp) / "gen"
            generator.write_text("#!/bin/sh\nfor to; do :; done\n"
                                 f"cp -R '{out_folder}/paxos_single' "
                                 f"'{out_folder}/paxos_single_check' \"$to\"\n", encoding="utf-8")
            generator.chmod(0o755)
            code, out = check("examples/paxos/paxos_single/out/paxos_single", generator=generator)
        self.assertEqual(code, 0, out)
        self.assertIn("hashes and regeneration match", out)
        self.assertNotIn("paxos_single_check", out)


class Regeneration(unittest.TestCase):
    """What a run with a generator compares."""

    def setUp(self):
        spec = importlib.util.spec_from_file_location("check_generated",
                                                      ROOT / "scripts/check-generated.py")
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)

    def test_a_crate_below_no_paths_file_is_a_problem(self):
        with tempfile.TemporaryDirectory() as tmp:
            crate = pathlib.Path(tmp) / "out" / "core"
            crate.mkdir(parents=True)
            found = self.module.check_regenerated("gen spec M.cfg out", [crate], "unused")
        self.assertEqual(found, ({crate: ["Cargo.toml: no config.path above the crate"]}, {}))

    def test_the_command_of_another_program_is_a_problem(self):
        crate = pathlib.Path("core")
        found = self.module.check_regenerated("cp a b", [crate], "unused")
        self.assertEqual(found, ({crate: ["Cargo.toml: a command for cp, not gen"]}, {}))


class Fresh(unittest.TestCase):
    """What a run says of committed crates that differ from a fresh generation. The stand-in for the
    generator records its arguments and copies the folder `fresh`."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        (self.root / "scripts").mkdir()
        for name in ("check-generated.py", "receipts.py", "spec_paths.py", "tla_text.py"):
            shutil.copy(ROOT / "scripts" / name, self.root / "scripts")
        self.write("examples/e/config.path",
                   "spec = spec\nconfig = spec\nlib = lib\npaper = paper\nout = out\n")
        for crate in ("core", "core_check"):
            for out in ("examples/e/out", "fresh"):
                self.generated(f"{out}/{crate}/Cargo.toml", "[package]\n", "#")
                self.generated(f"{out}/{crate}/src/lib.rs", "fn f() {}\n")
        self.write("gen", "#!/bin/sh\nfor to; do :; done\n"
                          f"echo \"$*\" >> '{self.root}/calls'\ncp -R '{self.root}/fresh/.' \"$to\"\n")
        (self.root / "gen").chmod(0o755)

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def generated(self, path, code, mark="//", inputs="aaa", flags="", obligations="checked"):
        """Writes a generated file with the header the generator gives it."""
        sha = hashlib.sha256(code.encode("utf-8")).hexdigest()
        lines = ["GENERATED CODE. DO NOT EDIT: more.", f"Inputs:     sha256 {inputs}",
                 f"Obligations: {obligations}", f"Command:    gen --check_crate {flags}spec M.cfg out",
                 f"Content:    sha256 {sha}"]
        self.write(path, "".join(f"{mark} {line}\n" for line in lines) + f"\n{code}")

    def check(self):
        """The exit code, the output and the generator's arguments of a run."""
        run = subprocess.run([sys.executable, self.root / "scripts/check-generated.py"],
                             env={**os.environ, "ULTRASTATE_GENERATOR": str(self.root / "gen")},
                             capture_output=True, text=True, check=False)
        calls = (self.root / "calls").read_text(encoding="utf-8").splitlines()
        self.assertEqual(list((self.root / "examples/e").glob(".check-generated-*")), [])
        return run.returncode, run.stdout, calls

    def test_the_obligations_are_skipped_once(self):
        _, _, calls = self.check()
        self.assertEqual(len(calls), 1)
        self.assertTrue(calls[0].startswith("--check_crate --skip_obligations /"), calls)
        for crate in ("core", "core_check"):
            self.generated(f"examples/e/out/{crate}/Cargo.toml", "[package]\n", "#",
                           flags="--skip_obligations ")
        code, out, calls = self.check()
        self.assertEqual((code, calls[1].count("--skip_obligations")), (0, 1), out)

    def test_headers_that_differ_in_other_lines_are_no_difference(self):
        self.generated("fresh/core/src/lib.rs", "fn f() {}\n", obligations="skipped")
        code, out, _ = self.check()
        self.assertEqual(code, 0, out)
        self.assertEqual(out.count("hashes and regeneration match"), 2)

    def test_other_code_from_the_same_inputs_lags(self):
        self.generated("fresh/core/src/lib.rs", "fn g() {}\n")
        self.generated("fresh/core/src/new.rs", "\n")
        self.generated("examples/e/out/core/src/old.rs", "\n")
        code, out, _ = self.check()
        self.assertEqual(code, 0, out)
        self.assertIn("examples/e/out/core: lags behind the generator, with the same inputs:\n"
                      "  src/lib.rs: differs from a fresh generation\n"
                      "  src/new.rs: generated, but not committed\n"
                      "  src/old.rs: committed, but not generated\n", out)
        self.assertIn("examples/e/out/core_check: 2 files, hashes and regeneration match", out)

    def test_other_inputs_fail_even_where_the_code_is_equal(self):
        self.generated("fresh/core/Cargo.toml", "[package]\n", "#", inputs="bbb")
        self.generated("fresh/core/src/lib.rs", "fn f() {}\n", inputs="bbb")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("examples/e/out/core/Cargo.toml: the headers name the inputs sha256 aaa, the "
                      "specification and the model are sha256 bbb", out)
        self.assertNotIn("lags", out)
        self.generated("fresh/core/src/lib.rs", "fn g() {}\n", inputs="bbb")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("examples/e/out/core/src/lib.rs: differs from a fresh generation", out)

    def test_a_file_of_other_inputs_in_a_crate_fails(self):
        self.generated("examples/e/out/core/src/lib.rs", "fn f() {}\n", inputs="bbb")
        self.assertEqual(self.check()[0], 1)

    def test_a_crate_that_is_not_committed_fails(self):
        self.generated("fresh/extra/Cargo.toml", "[package]\n", "#")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("examples/e/out/extra: generated, but not committed", out)

    def test_a_crate_the_generator_does_not_write_fails(self):
        shutil.rmtree(self.root / "fresh/core_check")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("the generator wrote no crate core_check", out)

    def test_a_file_edited_by_hand_fails_although_the_crate_lags(self):
        self.generated("fresh/core/src/lib.rs", "fn g() {}\n")
        file = self.root / "examples/e/out/core/src/lib.rs"
        file.write_text(file.read_text(encoding="utf-8") + "// More.\n", encoding="utf-8")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("examples/e/out/core/src/lib.rs: edited by hand", out)

    def test_a_generator_that_fails_is_a_problem(self):
        self.write("gen", f"#!/bin/sh\ntouch '{self.root}/calls'\necho broken >&2\nexit 1\n")
        code, out, _ = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("the generator failed:\nbroken", out)


if __name__ == "__main__":
    unittest.main()
