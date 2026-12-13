# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/watchdog.py.

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'

The model test runs only if TLA_RS names the tla-rs binary.
"""
import json
import os
import pathlib
import subprocess
import sys
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
ROOT = SCRIPTS.parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(SCRIPTS))
import watchdog  # noqa: E402

# Grows by 20 MB of written pages every 50 ms up to 2 GB, then exits 0.
GROW = ("import time\nheld = []\nfor _ in range(100):\n"
        "    held.append(b'x' * (20 << 20))\n    time.sleep(0.05)\n")


class WatchdogTests(unittest.TestCase):
    def test_ends_a_run_past_the_memory_cap(self):
        outcome = watchdog.run([sys.executable, "-c", GROW], cap_mb=100)
        self.assertEqual(outcome.reason, "memory")
        self.assertTrue(outcome.ended_by_watchdog())
        self.assertEqual(outcome.exit_code(), watchdog.EXIT_MEMORY)
        self.assertGreater(outcome.peak_mb, 100)
        self.assertLess(outcome.peak_mb, 1000)
        self.assertIn("memory cap of 100 MB", outcome.sentence())
        self.assertIn(f"peak {outcome.peak_mb:,.0f} MB", outcome.sentence())

    def test_ends_a_run_past_the_wall_time(self):
        outcome = watchdog.run([sys.executable, "-c", "import time; time.sleep(30)"],
                               cap_mb=1000, seconds=0.5)
        self.assertEqual(outcome.reason, "time")
        self.assertEqual(outcome.exit_code(), watchdog.EXIT_TIME)
        self.assertLess(outcome.wall_s, 10)

    def test_passes_on_the_status_of_a_run_within_its_caps(self):
        outcome = watchdog.run([sys.executable, "-c", "import sys; sys.exit(7)"], cap_mb=1000)
        self.assertEqual(outcome.reason, "exit")
        self.assertFalse(outcome.ended_by_watchdog())
        self.assertEqual(outcome.exit_code(), 7)

    def test_the_command_line_reports_cap_and_peak(self):
        result = subprocess.run(
            [sys.executable, str(SCRIPTS / "watchdog.py"), "--cap-mb", "100", "--",
             sys.executable, "-c", GROW],
            capture_output=True, text=True)
        self.assertEqual(result.returncode, watchdog.EXIT_MEMORY)
        lines = result.stderr.strip().splitlines()
        self.assertIn("ended past the memory cap of 100 MB (peak", lines[-2])
        summary = json.loads(lines[-1])
        self.assertEqual(summary["reason"], "memory")
        self.assertEqual(summary["cap_mb"], 100)
        self.assertGreater(summary["peak_rss_mb"], 100)

    @unittest.skipUnless(os.environ.get("TLA_RS"), "TLA_RS names no tla-rs binary")
    def test_ends_a_model_check_past_a_small_cap(self):
        # PaxosCommit reaches about 480 MB at one worker.
        model = ROOT / "conformance" / "models" / "transaction_commit"
        outcome = watchdog.run(
            [os.environ["TLA_RS"], "PaxosCommit.tla", "--config", "PaxosCommit.cfg"],
            cap_mb=64, cwd=model, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.assertEqual(outcome.reason, "memory")
        self.assertGreater(outcome.peak_mb, 64)


if __name__ == "__main__":
    unittest.main()
