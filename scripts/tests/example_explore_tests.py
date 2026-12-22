# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of whole runs of scripts/example-explore.py and scripts/example-receipt.py in a small
checkout, with stand-ins for the generator, cargo and the check binary:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import record_text  # noqa: E402

SCRIPTS = ("example-explore.py", "example-receipt.py", "example_crates.py", "exploration_record.py",
           "receipt_binary.py", "spec_paths.py", "watchdog.py")
# Writes the crate that `--folder_out_name` names and its check crate below the last argument.
GENERATOR = """#!/bin/sh
echo "gen $*" >> "{root}/calls"
for word; do
    case $word in --folder_out_name=*) name=${{word#*=}} ;; esac
    out=$word
done
mkdir -p "$out/$name/src" "$out/${{name}}_check/src/utils"
printf '# GENERATED CODE. DO NOT EDIT\\n# Model:      N = 3, Buggy = FALSE\\n\\n[package]\\n' \\
    > "$out/$name/Cargo.toml"
printf '// GENERATED CODE. DO NOT EDIT\\n\\nfn f() {{}}\\n' > "$out/$name/src/lib.rs"
cat > "$out/${{name}}_check/src/model.rs" <<END
Property::always("Safe", |_, s| s.safe()),
Property::always(
    "Agreed", |_, s| s.agreed()),
END
printf 'pub(crate) const REFUSED_SHA256: &str =\\n    "{refused}";\\n' \\
    > "$out/${{name}}_check/src/utils/sources.rs"
"""
# Puts the check binary in place.
CARGO = """#!/bin/sh
mkdir -p "$CARGO_TARGET_DIR/release"
for name in model; do cp "{root}/check" "$CARGO_TARGET_DIR/release/${{name}}_check"; done
"""
# Prints the file `<mode>.report`, after running the file `hook` if there is one; a run fails as its
# report does.
CHECK = """#!/bin/sh
echo "check $*" >> "{root}/calls"
if [ -f "{root}/hook" ]; then . "{root}/hook"; fi
cat "{root}/$1.report"
grep -q "verdict: pass" "{root}/$1.report"
"""
REPORTS = {
    "obligation_steps": "mode: obligation_steps\nmodel: N = 3\nthreads: 4\npairs admitted: 7000\n"
                        "pairs exact: 3500\npairs checked: 7000\npairs agreeing: 7000\n"
                        "arm Crash: exact 1, refilled 1\nseconds: 1.250\nverdict: pass\n",
    "steps": "mode: steps\nmodel: N = 3\nthreads: 4\nmax states: 300000\n"
             "ended: at the bound of 300000 states\nstates: 300000\nevents: 9\nsteps: 8\ndepth: 7\n"
             "seconds: 2.000\nviolated: none\npairs applied: 2500\npairs checked: 2500\n"
             "verdict: pass\n",
    "plain": "mode: plain\nthreads: 4\nmax states: none\nended: complete\nstates: 1234567\n"
             "events: 9\nsteps: 7654321\ndepth: 25\nseconds: 3.456\nviolated: none\n"
             "verdict: pass\n",
    "receipt": "verdict: pass\n"}


class Checkout(unittest.TestCase):
    """The checkout, with one example `e` and its model `M`."""

    def setUp(self):
        record_text.use_the_binary()
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name).resolve()
        (self.root / "scripts").mkdir()
        for name in SCRIPTS:
            shutil.copy(ROOT / "scripts" / name, self.root / "scripts")
        self.write("Cargo.toml", '[workspace]\nmembers = ["a"]\n\n[workspace.dependencies]\n'
                                 'tla-tools-eval = { git = "https://x", rev = "aaa111" }\n')
        self.write("Cargo.lock", "")
        self.write(record_text.CHECKS, "crate\tcheck\terror\n")
        self.write("e/config.path",
                   "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n")
        self.write("e/spec/config/M.tla", "---- MODULE M ----\nEXTENDS Node, Naturals\n====\n")
        self.write("e/spec/config/M.cfg", "SPECIFICATION Spec\n")
        self.write("e/spec/Node.tla", "---- MODULE Node ----\n====\n")
        (self.root / "e/out").mkdir()
        self.programs(self.hash_of(record_text.CHECKS))
        for mode, text in REPORTS.items():
            self.write(f"{mode}.report", text)
        self.file = self.root / "e/out/model.exploration.md"

    def write(self, path, text):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def programs(self, refused):
        """Writes the stand-ins; the generator holds the hash `refused` of the list."""
        for name, text in (("gen", GENERATOR), ("bin/cargo", CARGO), ("check", CHECK)):
            self.write(name, text.format(root=self.root, refused=refused))
            (self.root / name).chmod(0o755)

    def hash_of(self, path):
        return record_text.sha256_of(self.root / path)

    def script(self, name, *args):
        """The exit code and the output of the script, and the programs' calls."""
        self.write("calls", "")
        env = {**os.environ, "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}",
               "ULTRASTATE_GENERATOR": str(self.root / "gen"),
               "CARGO_TARGET_DIR": str(self.root / "target")}
        run = subprocess.run([sys.executable, self.root / "scripts" / name, "e", "model", *args],
                             env=env, capture_output=True, text=True, check=False)
        calls = (self.root / "calls").read_text(encoding="utf-8").splitlines()
        return run.returncode, run.stdout + run.stderr, calls


class Explore(Checkout):
    """What a run of example-explore.py checks and writes."""

    def recorded(self, *flags):
        """The text of the file that a run which passes writes, with its hash checked."""
        code, out, _ = self.script("example-explore.py", "M.cfg", "--record", *flags)
        self.assertEqual(code, 0, out)
        text = self.file.read_text(encoding="utf-8")
        self.assertTrue(record_text.sealed(text))
        return text

    def writes_nothing(self, problem, *flags):
        self.file.write_text("before", encoding="utf-8")
        code, out, calls = self.script("example-explore.py", "M.cfg", "--record", *flags)
        self.assertNotEqual(code, 0)
        self.assertIn(problem, out)
        self.assertEqual(self.file.read_text(encoding="utf-8"), "before")
        return calls

    def test_a_run_without_the_flag_writes_nothing(self):
        code, out, calls = self.script("example-explore.py", "M.cfg", "--threads=3")
        self.assertEqual((code, self.file.exists()), (0, False), out)
        self.assertEqual(calls[1:], ["check obligation_steps --threads=3",
                                     "check steps --max_states=300000 --threads=3",
                                     "check plain --threads=3"])
        for report in ("obligation_steps", "steps", "plain"):
            self.assertIn(REPORTS[report], out)

    def test_the_file_names_what_the_run_depends_on(self):
        text = self.recorded()
        core = record_text.core_sha256(self.root / "e/.receipt/model")
        self.assertEqual(record_text.named(text), [
            ("Configuration", "M.cfg", self.hash_of("e/spec/config/M.cfg")),
            ("Module", "M.tla", self.hash_of("e/spec/config/M.tla")),
            ("Module", "Node.tla", self.hash_of("e/spec/Node.tla")),
            ("Core", "model", core), ("Version", "tla-rs", "aaa111"),
            ("Refused errors", record_text.CHECKS, self.hash_of(record_text.CHECKS))])

    def test_the_file_states_the_claims_and_how_far_step_was_compared(self):
        text = self.recorded()
        for part in ["- Configuration: `M.cfg`, root module `M`\n- Bounds: N = 3, Buggy = FALSE\n",
                     "1,234,567 states, 7,654,321 steps, depth 25.",
                     "`Safe` and `Agreed` hold in every state explored.",
                     "every pair of node and event the obligations admit: 7,000 admitted, 7,000 "
                     "compared.",
                     "applies in the first 300,000 states: 2,500 applied, 2,500 compared.",
                     "`tla-rs` did not search the model.", "the successor sets were not compared."]:
            self.assertIn(part, text)
        self.assertNotIn("Violated", text)
        self.assertTrue(text.partition("## Run\n\n")[2].startswith(
            "- Threads: 4\n- obligation_steps: 1.2 s\n- steps: 2.0 s\n- plain: 3.5 s\n"), text)

    def test_a_model_smaller_than_the_bound_is_compared_on_every_state(self):
        self.write("steps.report", REPORTS["steps"].replace("at the bound of 300000 states",
                                                            "complete").replace("300000", "99"))
        self.assertIn("applies in all 99 states:", self.recorded())

    def test_a_model_that_must_fail(self):
        self.write("plain.report", REPORTS["plain"].replace("violated: none", "violated: Safe")
                   .replace("pass", "fail"))
        text = self.recorded("--violates=Safe")
        calls = (self.root / "calls").read_text(encoding="utf-8").splitlines()
        self.assertIn(" --skip_obligations ", calls[0])
        self.assertEqual(calls[1:], ["check plain"])
        for part in ["The model must violate `Safe`, and does", "`Agreed` holds in every state",
                     "`step` was not compared with `Step` on any pair, and the obligations were "
                     "skipped."]:
            self.assertIn(part, text)
        self.assertNotIn("Step agreement on", text)
        self.assertNotIn("The generator checked", text)

    def test_a_further_violated_claim_is_named(self):
        self.write("plain.report", REPORTS["plain"].replace(
            "violated: none", "violated: Agreed, Safe").replace("pass", "fail"))
        text = self.recorded("--violates=Safe")
        self.assertIn("**Violated too.** `Agreed`.", text)
        self.assertNotIn("in every state explored", text)

    def test_a_run_that_fails_writes_nothing(self):
        self.writes_nothing("must violate Safe", "--violates=Safe")
        for mode in ("obligation_steps", "steps", "plain"):
            with self.subTest(mode):
                self.write(f"{mode}.report", "verdict: fail\n")
                calls = self.writes_nothing("verdict: fail")
                self.assertTrue(calls[-1].startswith(f"check {mode}"), calls)
                self.write(f"{mode}.report", REPORTS[mode])

    def test_a_file_that_changes_during_the_run_stops_the_record(self):
        for path in ("e/spec/Node.tla", "e/spec/config/M.cfg", "e/.receipt/model/src/lib.rs",
                     record_text.CHECKS):
            with self.subTest(path):
                self.write("hook", f"echo '# more' >> '{self.root / path}'\n")
                self.writes_nothing("a file it names changed during the run")
                (self.root / "hook").unlink()
                self.programs(self.hash_of(record_text.CHECKS))

    def test_a_file_that_changes_while_the_generator_runs_stops_the_record(self):
        generator = self.root / "gen"
        generator.write_text(generator.read_text(encoding="utf-8")
                             + f"echo more >> '{self.root}/e/spec/config/M.cfg'\n", encoding="utf-8")
        self.writes_nothing("a file it names changed during the run")

    def test_a_generator_with_another_list_is_refused_before_the_run(self):
        self.programs("0" * 64)
        calls = self.writes_nothing("the generator was built with another conformance/refused")
        self.assertEqual(len(calls), 1)

    def test_a_claim_the_crate_does_not_evaluate_is_refused_before_the_run(self):
        calls = self.writes_nothing("does not evaluate Kept, Lost", "--claims=Safe,Kept,Lost")
        self.assertEqual(len(calls), 1)
        self.assertIn("`Safe` and `Agreed` hold", self.recorded("--claims=Safe,Agreed"))

    def test_a_missing_module_is_refused_before_the_generation(self):
        (self.root / "e/spec/Node.tla").unlink()
        self.assertEqual(self.writes_nothing("no module Node"), [])


class Receipt(Checkout):
    """What example-receipt.py gives the check binary."""

    def test_the_list_of_refused_errors_by_its_absolute_path(self):
        code, out, calls = self.script("example-receipt.py", "--config=M.cfg", "--verify")
        self.assertEqual(code, 0, out)
        self.assertEqual(calls[-1], f"check receipt --receipt={self.root}/e/out/model.receipt.md "
                                    f"--refused={self.root}/{record_text.CHECKS} --verify")


if __name__ == "__main__":
    unittest.main()
