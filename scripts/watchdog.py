#!/usr/bin/env python3
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Run a command under a cap on its resident memory and its wall time.

    scripts/watchdog.py --cap-mb 4000 [--seconds 600] [--log FILE] -- COMMAND [ARG ...]

The command runs in a process group of its own. Every 0.2 s the watchdog sums the resident
memory of the group's processes, so a checker's child processes count too. Past the cap, or past
the wall time, the group gets SIGTERM; if it still runs GRACE_S seconds later, or its memory
passes the cap by a quarter, it gets SIGKILL.

The last line on stderr is a JSON summary: the exit status, why the run ended (`exit`,
`memory`, `time`), the cap, the wall time and the peak. A run the watchdog ended also gets a
sentence naming the cap and the peak. `--log` appends the group's memory every 2 s, one JSON
object per line.

Exits with the command's own status if it ended by itself (128 + N if signal N ended it),
EXIT_MEMORY past the memory cap, and EXIT_TIME past the wall time.

`run` is the same watchdog for other scripts (scripts/conformance-gate.py).
"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time

EXIT_MEMORY = 120
EXIT_TIME = 124
GRACE_S = 5.0
SAMPLE_S = 0.2
LOG_S = 2.0


class Outcome:
    """How a watched run ended."""

    def __init__(self, status, reason, cap_mb, wall_s, peak_mb):
        self.status = status
        self.reason = reason
        self.cap_mb = cap_mb
        self.wall_s = wall_s
        self.peak_mb = peak_mb

    def ended_by_watchdog(self):
        return self.reason != "exit"

    def exit_code(self):
        if self.reason == "memory":
            return EXIT_MEMORY
        if self.reason == "time":
            return EXIT_TIME
        return self.status if self.status >= 0 else 128 - self.status

    def sentence(self):
        if self.reason == "memory":
            return (f"ended past the memory cap of {self.cap_mb:,} MB "
                    f"(peak {self.peak_mb:,.1f} MB, {self.wall_s:.1f} s)")
        if self.reason == "time":
            return (f"ended past the wall time after {self.wall_s:.1f} s "
                    f"(memory cap {self.cap_mb:,} MB, peak {self.peak_mb:,.0f} MB)")
        return f"exited with status {self.status} (peak {self.peak_mb:,.0f} MB, {self.wall_s:.1f} s)"

    def summary(self):
        return json.dumps({"status": self.status, "reason": self.reason, "cap_mb": self.cap_mb,
                           "wall_s": round(self.wall_s, 2), "peak_rss_mb": round(self.peak_mb, 1)})


def group_rss_mb(pgid):
    """The summed resident memory of the processes in group `pgid`, in MB."""
    out = subprocess.run(["ps", "-A", "-o", "pgid=,rss="], capture_output=True, text=True).stdout
    total_kb = 0
    for line in out.splitlines():
        fields = line.split()
        if len(fields) == 2 and fields[0].isdigit() and fields[1].isdigit() and int(fields[0]) == pgid:
            total_kb += int(fields[1])
    return total_kb / 1024


def signal_group(pgid, sig):
    try:
        os.killpg(pgid, sig)
    except ProcessLookupError:
        pass


def run(command, cap_mb, seconds=None, log=None, stdout=None, stderr=None, cwd=None):
    """Run `command` under the caps and return its Outcome. `stdout` and `stderr` are passed to
    subprocess.Popen."""
    start = time.monotonic()
    child = subprocess.Popen(command, start_new_session=True, stdout=stdout, stderr=stderr, cwd=cwd)
    peak, reason, termed, last_log = 0.0, "exit", None, -LOG_S
    while child.poll() is None:
        rss = group_rss_mb(child.pid)
        peak = max(peak, rss)
        now = time.monotonic() - start
        if log and now - last_log >= LOG_S:
            last_log = now
            with open(log, "a") as f:
                f.write(json.dumps({"t": round(now, 1), "total_mb": round(rss)}) + "\n")
        if termed is None and (rss > cap_mb or (seconds is not None and now > seconds)):
            reason = "memory" if rss > cap_mb else "time"
            termed = now
            signal_group(child.pid, signal.SIGTERM)
        elif termed is not None and (rss > cap_mb * 1.25 or now - termed > GRACE_S):
            signal_group(child.pid, signal.SIGKILL)
        time.sleep(SAMPLE_S)
    # The leader may exit before the rest of its group.
    signal_group(child.pid, signal.SIGKILL)
    return Outcome(child.returncode, reason, cap_mb, time.monotonic() - start, peak)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--cap-mb", type=int, required=True, help="resident memory cap of the group")
    parser.add_argument("--seconds", type=float, help="wall time cap")
    parser.add_argument("--log", help="file to append the group's memory to every 2 s")
    parser.add_argument("command", nargs=argparse.REMAINDER, help="the command, after --")
    args = parser.parse_args()
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("no command given")
    outcome = run(command, args.cap_mb, args.seconds, args.log)
    if outcome.ended_by_watchdog():
        print(f"watchdog: {' '.join(command)}: {outcome.sentence()}", file=sys.stderr)
    print(outcome.summary(), file=sys.stderr)
    sys.exit(outcome.exit_code())


if __name__ == "__main__":
    main()
