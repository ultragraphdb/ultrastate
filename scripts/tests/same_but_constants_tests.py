# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/same-but-constants.py on the cores of the generator's table, with differences
planted that it must refuse:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The generator is `ULTRASTATE_GENERATOR` when set, else the workspace's debug build, which the tests
build.
"""
import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
MACHINES = ROOT / "crates/ultrastate_codegen/tests/fixtures/machines"
SCRIPT = ROOT / "scripts/same-but-constants.py"
OPTIONS = ["--unsigned", "--in_place"]


def generator():
    """The path of the generator binary."""
    if given := os.environ.get("ULTRASTATE_GENERATOR"):
        return pathlib.Path(given).resolve()
    subprocess.run(["cargo", "build", "--quiet", "--manifest-path", ROOT / "Cargo.toml", "-p",
                    "ultrastate_codegen", "--bin", "gen"], check=True)
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    return target.resolve() / "debug/gen"


def load():
    """The script as a module."""
    spec = importlib.util.spec_from_file_location("same_but_constants", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Quantities(unittest.TestCase):
    """What a literal may stand for, and the sizes that tell it."""

    def setUp(self):
        self.module = load()

    def test_the_constants_and_the_bounds_and_length_of_each_interval(self):
        found = self.module.quantities(
            ["A == 0..(N - 1)\nB == x + 2 * N - 1..-(N+M)*2 \\cup f..3"],
            {"N": (3, 10, 100), "M": (1, 2, 5)})
        self.assertEqual(found, {
            (3, 10, 100), (1, 2, 5),
            (0, 0, 0), (2, 9, 99), (3, 10, 100),
            (5, 19, 199), (-8, -24, -210), (-12, -42, -408)})

    def test_the_third_sizes_keep_the_order_and_tell_each_value_apart(self):
        sizes = self.module.third_sizes({"A": 7, "B": -2, "C": 0, "D": 7, "E": -9}, 0)
        self.assertEqual(sorted(sizes, key=sizes.get), ["E", "B", "C", "A", "D"])
        self.assertLess(sizes["B"], 0)
        self.assertGreater(sizes["C"], 0)
        # 1009 is the first number tried for N, and the set gives it to a bound as well.
        third, by_number = self.module.told_apart(["A == 0..1009"], {"N": 3}, {"N": 9})
        self.assertNotEqual(third["N"], 1009)
        self.assertEqual((by_number[third["N"]], by_number[1009]), ((3, 9), (1009, 1009)))

    def test_constants_that_no_sizes_tell_apart_are_refused(self):
        self.module.TRIES = 1
        with self.assertRaisesRegex(self.module.Refused, "no sizes tell the constants N apart"):
            self.module.told_apart(["A == 0..1009"], {"N": 3}, {"N": 9})


class Literals(unittest.TestCase):
    """Which literals of three cores the sizes give."""

    def compared(self, *texts):
        module = load()
        streams = [module.rust_tokens.tokens(text) for text in texts]
        return module.compare(streams, {100: (3, 10), -100: (-3, -10), 5: (5, 5)})

    def test_a_literal_and_its_negative(self):
        self.assertEqual(self.compared("a - 3", "a - 10", "a - 100"), (None, 1))
        self.assertEqual(self.compared("(-3, 5)", "(-1_0, 5)", "(-100, 5)"), (None, 1))
        (_, what), _ = self.compared("(-3)", "(3)", "(-3)")
        self.assertEqual(what, "`-` in one and `3` in the other")

    def test_a_number_that_the_sizes_do_not_give(self):
        (at, what), sized = self.compared("[3, 7]", "[10, 8]", "[100, 9]")
        self.assertEqual((at, sized), (3, 1))
        self.assertEqual(what, "the literals 7 and 8, which no constant and no bound gives")

    def test_a_suffix_and_a_type_are_no_size(self):
        (_, what), _ = self.compared("3u8", "10u16", "100u16")
        self.assertEqual(what, "`3u8` in one and `10u16` in the other")
        int_type = [f"pub type Int = u{bits};" for bits in (8, 64, 16)]
        self.assertEqual(self.compared(*int_type), (None, 0))
        (_, what), _ = self.compared("type Int = u8;", "type Int = f64;", "type Int = u8;")
        self.assertEqual(what, "`u8` in one and `f64` in the other")


class Cores(unittest.TestCase):
    """The table of a repository of its own: the core at its model's sizes, and the one shipped."""

    @classmethod
    def setUpClass(cls):
        cls.generator = generator()
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.made = pathlib.Path(folder.name).resolve() / "made"
        shutil.copytree(MACHINES, cls.made / "spec")
        cls.generate("model", "Table.cfg")
        cls.generate("table", "TableProduction.cfg")

    @classmethod
    def generate(cls, name, sizes, options=tuple(OPTIONS)):
        flags = [f"--sizes=spec/{sizes}"] if sizes else []
        subprocess.run([cls.generator, *options, *flags, f"--folder_out_name={name}", "spec",
                        "spec/Table.cfg", "."], cwd=cls.made, check=True, capture_output=True)

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve() / "repository"
        shutil.copytree(self.made, self.root)

    def run_script(self, checked="model", shipped="table", gen=None):
        env = os.environ | {"ULTRASTATE_GENERATOR": str(gen or self.generator)}
        run = subprocess.run([sys.executable, SCRIPT, "--root", self.root, checked, shipped],
                             env=env, capture_output=True, text=True)
        self.assertEqual(run.stderr, "")
        return run.returncode, run.stdout

    def plant(self, crate, before, after, function=""):
        """Replaces the first `before` after `function` in the core `crate`; returns its line."""
        file = self.root / crate / "src/lib.rs"
        text = file.read_text(encoding="utf-8")
        at = text.index(before, text.index(function))
        file.write_text(text[:at] + after + text[at + len(before):], encoding="utf-8")
        return text.count("\n", 0, at) + 1

    def refused(self, *said, **cores):
        code, out = self.run_script(**cores)
        self.assertEqual(code, 1, out)
        for part in said:
            self.assertIn(part, out)

    def test_two_cores_that_only_the_sizes_tell_apart(self):
        code, out = self.run_script()
        self.assertEqual(code, 0, out)
        self.assertRegex(out, r"^model and table: 1 files, the same but for \d\d literals")

    def test_other_comments_and_layout_are_no_difference(self):
        self.plant("table", "    s.fresh = false;", "    // Now.\n    s.fresh =\n false;")
        self.assertEqual(self.run_script()[0], 0)

    def test_a_changed_literal_of_an_arm(self):
        line = self.plant("table", "== 0", "== 1", "fn step_open(")
        self.refused(f"model/src/lib.rs:{line} and table/src/lib.rs:{line}: the literals 0 and 1, "
                     "where the sizes give 0 and 0")

    def test_a_missing_statement(self):
        line = self.plant("table", "    s.fresh = false;\n", "", "fn step_clear_in_place(")
        self.refused(f"table/src/lib.rs:{line}: `s` in one and `None` in the other")

    def test_a_swapped_comparison(self):
        line = self.plant("table", "e_slot < s.size", "e_slot > s.size", "fn step_set(")
        self.refused(f"table/src/lib.rs:{line}: `<` in one and `>` in the other")

    def test_a_literal_that_belongs_to_another_constant(self):
        """The model gives both constants 3, so the pair of literals is one that the sizes give."""
        line = self.plant("table", "(0..=65536).contains(&size)",
                          "(0..=9223372036854775807).contains(&size)")
        self.refused(f"table/src/lib.rs:{line}: the literals 3 and 9223372036854775807, where the "
                     "sizes give 3 and 65536")

    def test_a_bound_of_the_model_in_the_shipped_core(self):
        line = self.plant("table", "(0..=65535).contains(&slot)", "(0..=2).contains(&slot)")
        self.refused(f"table/src/lib.rs:{line}: the literals 2 and 2, where the sizes give "
                     "2 and 65535")

    def test_a_storage_type_but_that_of_int(self):
        self.plant("table", "pub type Set = u128;", "pub type Set = u64;")
        self.refused("`u128` in one and `u64` in the other")

    def test_a_file_of_one_core_alone(self):
        (self.root / "table/src/more.rs").write_text("fn f() {}\n", encoding="utf-8")
        self.refused("src/more.rs: not in model")

    def test_a_generator_that_prints_other_code_at_other_sizes(self):
        stand_in = self.root / "gen"
        stand_in.write_text(
            f"#!/bin/sh\n'{self.generator}' \"$@\" || exit 1\nfor out; do :; done\n"
            "sed -i.old 's/s.fresh = false/s.fresh = true/' \"$out/third/src/lib.rs\"\n"
            "rm \"$out/third/src/lib.rs.old\"\n", encoding="utf-8")
        stand_in.chmod(0o755)
        self.refused("`false` in both, but `true` in the core generated at other sizes",
                     gen=stand_in)

    def test_a_generator_that_fails(self):
        (self.root / "spec/Table.cfg").write_text("CONSTANTS\n  MaxSlots = 3\n", encoding="utf-8")
        self.refused("the generator failed at MaxSlots = 1009, MaxTime = ")

    def test_cores_that_are_no_pair(self):
        self.refused(f"{self.root}/table was generated for MaxSlots = 65536, MaxTime = "
                     "9223372036854775807, not for its model's MaxSlots = 3, MaxTime = 3",
                     checked="table")
        self.refused(f"{self.root}/spec holds no Cargo.toml", checked="spec")
        plain = ("plain", None), ("signed", "Table.cfg")
        for (name, sizes), options in zip(plain, (OPTIONS, ["--in_place"])):
            subprocess.run([self.generator, *options,
                            *([f"--sizes=spec/{sizes}"] if sizes else []),
                            f"--folder_out_name={name}", "spec", "spec/Table.cfg", "."],
                           cwd=self.root, check=True, capture_output=True)
        self.refused(f"{self.root}/plain was generated without --sizes", checked="plain")
        self.refused("the cores were generated with the options ['--in_place'] and "
                     "['--in_place', '--unsigned']", checked="signed")

    def test_no_generator(self):
        env = {k: v for k, v in os.environ.items() if k != "ULTRASTATE_GENERATOR"}
        run = subprocess.run([sys.executable, SCRIPT, "model", "table"], env=env,
                             capture_output=True, text=True)
        self.assertEqual((run.returncode, run.stdout),
                         (1, "set ULTRASTATE_GENERATOR to the generator binary\n"))


if __name__ == "__main__":
    unittest.main()
