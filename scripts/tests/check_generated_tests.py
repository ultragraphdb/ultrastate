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
sys.path.insert(0, str(ROOT / "scripts/tests"))
import record_text  # noqa: E402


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
            found = self.module.check_regenerated("gen spec M.cfg out", [crate], "unused",
                                                  pathlib.Path(tmp))
        self.assertEqual(found, ({crate: ["Cargo.toml: no config.path above the crate, and none "
                                          "names the specification spec"]}, {}))

    def test_the_command_of_another_program_is_a_problem(self):
        crate = pathlib.Path("core")
        found = self.module.check_regenerated("cp a b", [crate], "unused", ROOT)
        self.assertEqual(found, ({crate: ["Cargo.toml: a command for cp, not gen"]}, {}))


class StandIn(unittest.TestCase):
    """A small checkout with one specification and its two crates. The stand-in for the generator
    records its arguments and copies the folder `fresh`."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        (self.root / "scripts").mkdir()
        for name in ("check-generated.py", "other_root.py", "receipt_binary.py", "spec_paths.py"):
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


class Fresh(StandIn):
    """What a run says of committed crates that differ from a fresh generation."""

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


class OtherRoot(StandIn):
    """Runs from the small checkout on another repository, whose specification lies in `verify/x`
    and whose crates lie in `crates`."""

    def setUp(self):
        super().setUp()
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.own, self.root = self.root, pathlib.Path(folder.name).resolve()
        record_text.use_the_binary()
        for root in (self.own, self.root):
            (root / "conformance/refused").mkdir(parents=True)
            (root / record_text.CHECKS).write_text("a\tb\tan error\n", encoding="utf-8")
            (root / "conformance/pins").write_text("tla-rs = abc1\n", encoding="utf-8")
        for name in ("x", "y"):
            self.write(f"verify/{name}/config.path", "spec = spec\nconfig = config\nlib = lib\n"
                       "paper = paper\nout = out\n")
        self.command = "gen --sizes=old/config/P.cfg verify/x/spec old/config/M.cfg crates"
        for crate in ("core", "core_check"):
            for place in ("crates", "target/crates", ".hidden"):
                self.recorded(f"{place}/{crate}")

    def recorded(self, crate):
        """Writes a crate that names the command of this repository."""
        self.generated(f"{crate}/Cargo.toml", "[package]\n", "#")
        self.generated(f"{crate}/src/lib.rs", "fn f() {}\n")
        file = self.root / crate / "Cargo.toml"
        lines = file.read_text(encoding="utf-8").split("\n")
        file.write_text("\n".join(f"# Command:    {self.command}" if "Command:" in line else line
                                  for line in lines), encoding="utf-8")

    def check(self, *folders):
        run = subprocess.run([sys.executable, self.own / "scripts/check-generated.py", "--root",
                              self.root, *folders],
                             env={**os.environ, "ULTRASTATE_GENERATOR": str(self.own / "gen")},
                             capture_output=True, text=True, check=False)
        calls = self.own / "calls"
        return run.returncode, run.stdout, calls.read_text().splitlines() if calls.exists() else []

    def test_its_crates_from_the_specification_their_command_names(self):
        code, out, calls = self.check()
        self.assertEqual(code, 0, out)
        self.assertEqual([line.split(":")[0] for line in out.splitlines()],
                         ["crates/core", "crates/core_check"])
        self.assertEqual(out.count("hashes and regeneration match"), 2)
        x = self.root / "verify/x"
        self.assertEqual(len(calls), 1)
        self.assertTrue(calls[0].startswith(f"--sizes={x}/config/P.cfg --skip_obligations "
                                            f"{x}/spec {x}/config/M.cfg "), calls)

    def test_a_folder_below_it(self):
        self.assertEqual(self.check("crates")[0], 0)
        self.assertEqual(self.check("examples")[:2],
                         (1, "no generated crates under examples\n"))

    def test_no_specification_the_command_names(self):
        shutil.rmtree(self.root / "verify/x")
        code, out, _ = self.check()
        self.assertEqual(code, 1)
        self.assertIn("crates/core/Cargo.toml: no config.path above the crate, and none names the "
                      "specification verify/x/spec", out)

    def test_other_refused_errors_or_another_pin_stop_it(self):
        self.write(record_text.CHECKS, "a\tb\tan error \n")
        self.write("conformance/pins", "tla-rs = abc2\n")
        self.assertEqual(self.check(), (1, "\n".join([
            f"{record_text.CHECKS} in {self.root} differs from the one in {self.own}",
            f"{self.root} pins tla-rs = abc2, {self.own} pins tla-rs = abc1", ""]), []))
        (self.root / record_text.CHECKS).unlink()
        self.assertIn(f"{self.root} has no {record_text.CHECKS}; copy it from {self.own}",
                      self.check()[1])


if __name__ == "__main__":
    unittest.main()
