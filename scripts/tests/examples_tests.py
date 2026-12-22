# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/examples.sh in a copy whose programs only record how they are called:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import re
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
STUB = """#!/bin/sh
echo "$(basename "$0") $*" >> "$CALLS"
if [ "$(basename "$0")" = check-generated.py ]; then
    echo "with the generator ${ULTRASTATE_GENERATOR:-none}" >> "$CALLS"
fi
echo "test result: ok. ${PASSED:-3} passed"
"""
PROGRAMS = ("watchdog.py", "check-generated.py", "example-cover.py", "example-explore.py",
            "example-receipt.py")


class Examples(unittest.TestCase):
    """What each command line runs."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        (self.root / "scripts").mkdir()
        (self.root / "bin").mkdir()
        shutil.copy(ROOT / "scripts/examples.sh", self.root / "scripts")
        for stub in [self.root / "bin/cargo", *(self.root / "scripts" / p for p in PROGRAMS)]:
            stub.write_text(STUB, encoding="utf-8")
            stub.chmod(0o755)

    def run_script(self, *args, **env):
        """The exit code of the script on `args`, and the calls it made."""
        calls = self.root / "calls"
        calls.write_text("", encoding="utf-8")
        base = {k: v for k, v in os.environ.items() if k not in ("THREADS", "CARGO_TARGET_DIR")}
        path = f"{self.root / 'bin'}:{base['PATH']}"
        run = subprocess.run([self.root / "scripts/examples.sh", *args], capture_output=True,
                             env={**base, "PATH": path, "CALLS": str(calls), **env})
        return run.returncode, calls.read_text(encoding="utf-8").splitlines()

    def test_every_target_of_the_makefile_runs(self):
        lines = re.findall(r"^\t@scripts/examples\.sh (.+)$",
                           (ROOT / "makefile").read_text(encoding="utf-8"), re.MULTILINE)
        self.assertGreater(len(lines), 10)
        for line in lines:
            with self.subTest(line):
                code, calls = self.run_script(*line.split())
                self.assertEqual(code, 0)
                self.assertTrue(calls)

    def test_a_receipt_is_verified_only_with_the_flag_before_its_name(self):
        for name in ("election", "synod", "synod-larger", "multi-paxos", "vsr", "vsr-log", "raft",
                     "raft-sessions", "raft-reads", "raft-transfer"):
            with self.subTest(name):
                code, calls = self.run_script("receipt", "--verify", name)
                self.assertEqual((code, calls[-1].endswith(" --verify")), (0, True))
                code, calls = self.run_script("receipt", name)
                self.assertEqual((code, "--verify" in calls[-1]), (0, False))
                self.assertEqual(self.run_script("receipt", name, "--verify"), (2, []))

    def test_the_synods_receipt_is_given_the_list_of_refused_errors(self):
        for args in (["synod"], ["--verify", "synod"]):
            _, calls = self.run_script("receipt", *args)
            self.assertIn(" --refused=conformance/refused/checks.txt", calls[-1])

    def test_the_nightly_explorations_are_recorded_and_the_elections_is_not(self):
        for name in ("multi-paxos-ballots", "vsr-paper", "vsr-views", "raft-values", "raft-terms",
                     "raft-sessions-log", "raft-reads-terms", "raft-transfer-servers",
                     "election-bug"):
            with self.subTest(name):
                _, calls = self.run_script("check", name)
                self.assertTrue(calls[-1].startswith("example-explore.py "), calls)
                self.assertEqual(" --record" in calls[-1], name != "election-bug")

    def test_the_explorations_of_raft_name_the_claims_they_must_evaluate(self):
        for name in ("raft-values", "raft-terms"):
            with self.subTest(name):
                _, calls = self.run_script("check", name)
                self.assertIn(" --claims=ElectionSafety,LogMatching,LeaderCompleteness,"
                              "AppliedCommitted,StateMachineSafety", calls[-1])

    def test_each_push_runs_the_covering_search_of_raft_and_its_bug(self):
        _, calls = self.run_script("ci", "raft")
        searches = [call for call in calls if call.startswith("example-cover.py")]
        self.assertEqual(["--violates=LeaderCompleteness" in call for call in searches],
                         [False, True])
        self.assertFalse(any("--compare" in call for call in searches))

    def test_every_example_is_compared_with_a_fresh_generation(self):
        for name in ("election", "synod", "multi-paxos", "vsr", "raft"):
            with self.subTest(name):
                _, calls = self.run_script("ci", name)
                compared = [i for i, call in enumerate(calls) if call.startswith("check-generated")]
                self.assertEqual(len(compared), 1)
                self.assertIn("cargo build --release -p ultrastate_codegen --bin gen",
                              calls[:compared[0]])
                self.assertEqual(calls[compared[0] + 1], "with the generator target/release/gen")

    def test_each_extension_of_raft_is_compared_and_checked(self):
        code, calls = self.run_script("ci", "raft-extensions")
        self.assertEqual(code, 0)
        self.assertIn("cargo build --release -p ultrastate_codegen --bin gen", calls[0])
        for name in ("raft_sessions", "raft_reads", "raft_transfer"):
            with self.subTest(name):
                compared = calls.index(f"check-generated.py examples/raft/{name}")
                self.assertEqual(calls[compared + 1], "with the generator target/release/gen")
                modes = [call.partition(f"-p {name}_check -- ")[2].split()[0] for call in calls
                         if "watchdog" in call and f"-p {name}_check -- " in call]
                self.assertEqual(modes, ["alpha", "obligation_steps", "steps", "edges"])

    def test_refuses_what_it_does_not_know(self):
        for args in ([], ["ci"], ["ci", "x"], ["check", "x"], ["receipt"], ["receipt", "x"],
                     ["receipt", "--verify"], ["ci", "raft", "x"], ["check", "synod", "x"],
                     ["modes", "raft"]):
            with self.subTest(args):
                self.assertEqual(self.run_script(*args), (2, []))

    def test_passes_the_threads_on(self):
        _, calls = self.run_script("check", "raft-terms", THREADS="3")
        self.assertTrue(calls[-1].endswith(" --threads=3"), calls)

    def test_the_election_checks_every_state_and_its_bug(self):
        code, calls = self.run_script("ci", "election")
        self.assertEqual(code, 0)
        modes = [call.partition("-p election_check -- ")[2] for call in calls if "watchdog" in call]
        self.assertEqual([m.strip() for m in modes], ["alpha", "obligation_steps", "steps", "edges"])
        self.assertIn("--violates=OneLeader", calls[-1])

    def test_the_bug_control_fails_when_its_tests_did_not_run(self):
        code, _ = self.run_script("check", "synod-bug", PASSED="0")
        self.assertEqual(code, 1)


if __name__ == "__main__":
    unittest.main()
