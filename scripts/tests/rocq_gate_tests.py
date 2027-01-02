# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/rocq-gate.sh: which programs it calls, with stand-ins for the binaries
`ultrastate_receipts`, `rocq_gen`, and `rust_gen`, whose own tests are those of their crates.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import os
import pathlib
import subprocess
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
LIBRARY = SCRIPTS.parent / "rocq/lib"

# Logs its arguments after its name, prints a stub file for the command (preferring specific
# subcommand variants for `stale --targets <kind>`, `status <path>`, and `gate --core`) and exits
# with the matching `.code` file or 0.
FAKE = """#!/bin/sh
echo "{name} $*" >> "{folder}/calls"
key="$1"
if [ "$1" = "stale" ] && [ "$2" = "--targets" ] && [ -n "$3" ]; then
    if [ -f "{folder}/{name}.stale.$3" ] || [ -f "{folder}/{name}.stale.$3.code" ]; then
        key="stale.$3"
    fi
elif [ "$1" = "status" ] && [ -n "$2" ]; then
    base=$(basename "$2")
    if [ -f "{folder}/{name}.status.$base" ] || [ -f "{folder}/{name}.status.$base.code" ]; then
        key="status.$base"
    fi
elif [ "$1" = "gate" ] && [ -n "$2" ]; then
    case "$2" in
        --core | --covering | --states | --cluster)
            sub="${{2#--}}"
            if [ -f "{folder}/{name}.gate.$sub" ] || [ -f "{folder}/{name}.gate.$sub.code" ]; then
                key="gate.$sub"
            fi ;;
    esac
fi
cat "{folder}/{name}.$key" 2>/dev/null
exit "$(cat "{folder}/{name}.$key.code" 2>/dev/null || echo 0)"
"""


class RocqGateTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name).resolve()
        self.environment = dict(os.environ)
        for name, variable in (
            ("receipts", "ULTRASTATE_RECEIPTS"),
            ("gen", "ULTRASTATE_ROCQ_GEN"),
            ("rust_gen", "ULTRASTATE_RUST_GEN"),
        ):
            fake = self.folder / name
            fake.write_text(FAKE.format(name=name, folder=self.folder), encoding="utf-8")
            fake.chmod(0o755)
            self.environment[variable] = str(fake)
        self.root = self.folder / "root"
        self.proof("own", "source rocq   # no TLA+\nproperty P\n")
        self.proof("a/translated", "module M\n# source rocq\nproperty P\n")

    def proof(self, name, text):
        file = self.root / name / "rocq/proof.txt"
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def core(self, name, text="crate demo_core\ninstance mkConstants 1\n"):
        file = self.root / name / "rocq/core.txt"
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def write(self, name, text):
        (self.folder / name).write_text(text, encoding="utf-8")

    def main(self, *arguments):
        done = subprocess.run([SCRIPTS / "rocq-gate.sh", "--root", "root", *arguments],
                              cwd=self.folder, env=self.environment, capture_output=True, text=True,
                              check=False)
        calls = self.folder / "calls"
        found = calls.read_text(encoding="utf-8").splitlines() if calls.exists() else []
        calls.unlink(missing_ok=True)
        return done.returncode, [call.replace(f"--root {self.root} --library {LIBRARY}", "AT")
                                 .replace(str(self.root), "ROOT") for call in found], done

    TRANSLATED = [
        "gen --check ROOT/a/translated/rocq",
        "receipts names rocq ROOT/a/translated AT",
        "gen --cases ROOT/target/rocq/a/translated/cases ROOT/a/translated/rocq",
        "receipts gate AT ROOT/a/translated --cases ROOT/target/rocq/a/translated/cases",
    ]

    def test_a_translated_specification_is_compared(self):
        self.write("receipts.names", "- Module `M.tla`: `1`\n")
        code, calls, _ = self.main("root/a/translated")
        self.assertEqual((code, calls), (0, self.TRANSLATED))
        sources = self.root / "target/rocq/a/translated/cases/sources.txt"
        self.assertEqual(sources.read_text(encoding="utf-8"), "- Module `M.tla`: `1`\n")

    def test_one_written_in_rocq_is_not(self):
        code, calls, _ = self.main("root/own", "--only", "L", "theorem")
        self.assertEqual((code, calls), (0, ["receipts gate AT ROOT/own --only L theorem"]))

    def test_without_a_folder_it_takes_what_is_not_current(self):
        stale_rocq = "receipts stale --targets rocq AT"
        stale_cores = "receipts stale --targets cores AT"
        stale_clusters = "receipts stale --targets clusters AT"
        self.write("receipts.stale", "[]\n")
        code, calls, done = self.main()
        self.assertEqual(
            (code, calls, done.stdout),
            (0, [stale_rocq, stale_cores, stale_clusters], "rocq-gate: every record is current\n"),
        )
        entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/rocq.receipt.md"}}'
        self.write("receipts.stale.rocq", f'[{entry.format("own")}, {entry.format("a/translated")}]\n')
        self.write("receipts.stale.cores", "[]\n")
        self.write("receipts.stale.clusters", "[]\n")
        code, calls, _ = self.main()
        self.assertEqual(
            (code, calls),
            (0, [stale_rocq, stale_cores, stale_clusters, "receipts gate AT ROOT/own", *self.TRANSLATED]),
        )

    def test_the_self_test_comes_first_and_ends_the_run(self):
        test_rocq = f"receipts gate --self-test --root {SCRIPTS.parent}"
        test_core = f"receipts gate --core --self-test --root {SCRIPTS.parent}"
        test_cov = f"receipts gate --covering --self-test --root {SCRIPTS.parent}"
        test_states = f"receipts gate --states --self-test --root {SCRIPTS.parent}"
        test_cluster = f"receipts gate --cluster --self-test --root {SCRIPTS.parent}"
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual(
            (code, calls),
            (0, [test_rocq, test_core, test_cov, test_states, test_cluster, "receipts gate AT ROOT/own"]),
        )
        self.write("receipts.gate.code", "1")
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual((code, calls), (1, [test_rocq]))
        self.write("receipts.gate.code", "0")
        self.write("receipts.gate.core.code", "1")
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual((code, calls), (1, [test_rocq, test_core]))
        self.write("receipts.gate.core.code", "0")
        self.write("receipts.gate.cluster.code", "1")
        code, calls, _ = self.main("--self-test", "root/own")
        self.assertEqual((code, calls), (1, [test_rocq, test_core, test_cov, test_states, test_cluster]))

    def test_core_mode_generates_lemmas_when_stale_and_skips_when_current(self):
        self.core("own")
        self.write("receipts.status.core.receipt.md", "stale\n")
        self.write("receipts.status.rocq.receipt.md", "current\n")
        code, calls, _ = self.main("--core", "root/own")
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts status ROOT/own/rocq/rocq.receipt.md AT",
                    "rust_gen --lemmas-only --files=ROOT/target/rocq/own/core AT ROOT/own/rocq",
                    "receipts gate --core AT ROOT/own --files ROOT/target/rocq/own/core",
                ],
            ),
        )
        self.write("receipts.status.core.receipt.md", "current\n")
        code, calls, _ = self.main("--core", "root/own")
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts status ROOT/own/rocq/rocq.receipt.md AT",
                    "receipts gate --core AT ROOT/own --files ROOT/target/rocq/own/core",
                ],
            ),
        )
        test_core = f"receipts gate --core --self-test --root {SCRIPTS.parent}"
        self.write("receipts.stale.cores", "[]\n")
        code, calls, done = self.main("--core", "--self-test")
        self.assertEqual(
            (code, calls, done.stdout),
            (
                0,
                [test_core, "receipts stale --targets cores AT"],
                "rocq-gate: every core record is current\n",
            ),
        )

    def test_spec_with_core_runs_core_once_and_deduplicates_stale_cores(self):
        self.core("own")
        self.proof("other", "source rocq\nproperty P\n")
        self.core("other")
        self.write("receipts.status.core.receipt.md", "stale\n")
        self.write("receipts.status.rocq.receipt.md", "current\n")
        rocq_entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/rocq.receipt.md"}}'
        core_entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/core.receipt.md"}}'
        self.write("receipts.stale.rocq", f'[{rocq_entry.format("own")}]\n')
        self.write(
            "receipts.stale.cores",
            f'[{core_entry.format("own")}, {core_entry.format("other")}]\n',
        )
        code, calls, _ = self.main()
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts stale --targets rocq AT",
                    "receipts stale --targets cores AT",
                    "receipts stale --targets clusters AT",
                    "receipts gate AT ROOT/own",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts status ROOT/own/rocq/rocq.receipt.md AT",
                    "rust_gen --lemmas-only --files=ROOT/target/rocq/own/core AT ROOT/own/rocq",
                    "receipts gate --core AT ROOT/own --files ROOT/target/rocq/own/core",
                    "receipts status ROOT/other/rocq/core.receipt.md AT",
                    "receipts status ROOT/other/rocq/rocq.receipt.md AT",
                    "rust_gen --lemmas-only --files=ROOT/target/rocq/other/core AT ROOT/other/rocq",
                    "receipts gate --core AT ROOT/other --files ROOT/target/rocq/other/core",
                ],
            ),
        )
        code, calls, _ = self.main("root/own", "--only", "theorem")
        self.assertEqual((code, calls), (0, ["receipts gate AT ROOT/own --only theorem"]))

    def test_cluster_mode_and_default_chaining_generate_once_per_folder(self):
        cluster_txt = "crate demo_core\ncluster DemoCluster\nset full\ninstance mkConstants 2 2\n"
        self.core("own", cluster_txt)
        self.proof("other", "source rocq\nproperty P\n")
        self.core("other", cluster_txt)
        self.write("receipts.status.rocq.receipt.md", "current\n")
        self.write("receipts.status.core.receipt.md", "stale\n")
        self.write("receipts.status.cluster.receipt.md", "stale\n")
        code, calls, _ = self.main("--cluster", "root/own")
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts status ROOT/own/rocq/cluster.receipt.md AT",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts gate --cluster AT ROOT/own --files ROOT/target/rocq/own/core",
                ],
            ),
        )
        self.write("receipts.status.core.receipt.md", "current\n")
        code, calls, _ = self.main("--cluster", "root/own")
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts status ROOT/own/rocq/cluster.receipt.md AT",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "rust_gen --lemmas-only --files=ROOT/target/rocq/own/core AT ROOT/own/rocq",
                    "receipts gate --cluster AT ROOT/own --files ROOT/target/rocq/own/core",
                ],
            ),
        )
        self.write("receipts.status.cluster.receipt.md", "current\n")
        code, calls, _ = self.main("--cluster", "root/own")
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts status ROOT/own/rocq/cluster.receipt.md AT",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts gate --cluster AT ROOT/own --files ROOT/target/rocq/own/core",
                ],
            ),
        )
        test_cluster = f"receipts gate --cluster --self-test --root {SCRIPTS.parent}"
        self.write("receipts.stale.clusters", "[]\n")
        code, calls, done = self.main("--cluster", "--self-test")
        self.assertEqual(
            (code, calls, done.stdout),
            (
                0,
                [test_cluster, "receipts stale --targets clusters AT"],
                "rocq-gate: every cluster record is current\n",
            ),
        )
        self.write("receipts.status.core.receipt.md", "stale\n")
        self.write("receipts.status.cluster.receipt.md", "stale\n")
        rocq_entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/rocq.receipt.md"}}'
        core_entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/core.receipt.md"}}'
        cluster_entry = '{{"name": "x", "target": "check-rocq-proofs", "file": "{}/rocq/cluster.receipt.md"}}'
        self.write("receipts.stale.rocq", f'[{rocq_entry.format("own")}]\n')
        self.write("receipts.stale.cores", f'[{core_entry.format("own")}]\n')
        self.write(
            "receipts.stale.clusters",
            f'[{cluster_entry.format("own")}, {cluster_entry.format("other")}]\n',
        )
        code, calls, _ = self.main()
        self.assertEqual(
            (code, calls),
            (
                0,
                [
                    "receipts stale --targets rocq AT",
                    "receipts stale --targets cores AT",
                    "receipts stale --targets clusters AT",
                    "receipts gate AT ROOT/own",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts status ROOT/own/rocq/rocq.receipt.md AT",
                    "rust_gen --lemmas-only --files=ROOT/target/rocq/own/core AT ROOT/own/rocq",
                    "receipts gate --core AT ROOT/own --files ROOT/target/rocq/own/core",
                    "receipts status ROOT/own/rocq/cluster.receipt.md AT",
                    "receipts status ROOT/own/rocq/core.receipt.md AT",
                    "receipts gate --cluster AT ROOT/own --files ROOT/target/rocq/own/core",
                    "receipts status ROOT/other/rocq/cluster.receipt.md AT",
                    "receipts status ROOT/other/rocq/core.receipt.md AT",
                    "receipts gate --cluster AT ROOT/other --files ROOT/target/rocq/other/core",
                ],
            ),
        )

    def test_covering_and_states_modes_handle_specs_and_fixtures(self):
        self.core("own", "crate demo_core\ncluster DemoCluster\nset full\ninstance mkConstants 2 2\n")
        fixture = self.root / "fix" / "fixture.txt"
        fixture.parent.mkdir(parents=True, exist_ok=True)
        fixture.write_text("base paxos_single\n", encoding="utf-8")
        for flag in ("--covering", "--states"):
            with self.subTest(flag):
                code, calls, _ = self.main(flag, "root/own")
                self.assertEqual(
                    (code, calls),
                    (
                        0,
                        [
                            "rust_gen --lemmas-only --files=ROOT/target/rocq/own/core AT ROOT/own/rocq",
                            f"receipts gate {flag} AT ROOT/own --files ROOT/target/rocq/own/core",
                        ],
                    ),
                )
                code, calls, _ = self.main(flag, "root/fix")
                self.assertEqual((code, calls), (0, [f"receipts gate {flag} AT ROOT/fix --files ROOT/fix"]))
                test_flag = f"receipts gate {flag} --self-test --root {SCRIPTS.parent}"
                code, calls, _ = self.main(flag, "--self-test")
                self.assertEqual((code, calls), (0, [test_flag]))

    def test_one_that_is_not_proved_does_not_stop_the_next(self):
        self.write("receipts.gate.code", "1")
        code, calls, _ = self.main("root/own", "root/a/translated")
        self.assertEqual((code, calls), (1, ["receipts gate AT ROOT/own", *self.TRANSLATED]))
        self.write("receipts.gate.code", "2")
        code, calls, _ = self.main("root/own", "root/a/translated")
        self.assertEqual((code, calls), (2, ["receipts gate AT ROOT/own"]))

    def test_a_translation_that_is_not_as_generated(self):
        self.write("gen.--check.code", "1")
        code, calls, done = self.main("root/a/translated", "root/own")
        self.assertEqual((code, calls), (1, [self.TRANSLATED[0], "receipts gate AT ROOT/own"]))
        self.assertIn("generate", done.stderr)

    def test_a_step_that_cannot_run(self):
        for name, count in (("receipts.names", 2), ("gen.--cases", 3)):
            with self.subTest(name):
                self.write(f"{name}.code", "1")
                self.assertEqual(self.main("root/a/translated")[:2], (2, self.TRANSLATED[:count]))
                self.write(f"{name}.code", "0")
        self.write("receipts.stale.code", "1")
        self.assertEqual(self.main()[0], 2)

    def test_a_command_line_it_does_not_take(self):
        self.core("own")
        for arguments in (["--other"], ["--only", "L"], ["root/own", "--only"], ["--root"],
                          ["--root", "none"], ["root/none"], ["--core", "root/own", "--only", "L"],
                          ["--core", "--cluster"], ["--cluster", "root/own", "--only", "L"],
                          ["--covering"], ["--states"], ["--cluster", "root/own"],
                          ["--core", "root/other"]):
            with self.subTest(arguments):
                self.assertEqual(self.main(*arguments)[:2], (2, []))


if __name__ == "__main__":
    unittest.main()
