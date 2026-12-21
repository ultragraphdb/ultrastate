// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Runs a program that would take all of the machine's memory, or never end, were the code under test
//! wrong.

use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// A program that runs longer is killed, and its test fails.
const MOST_TIME: Duration = Duration::from_secs(60);

/// A program whose resident memory passes this, in KB, is killed, and its test fails.
const MOST_MEMORY_KB: u64 = 1 << 20;

/// The output of `command`, and its peak resident memory in MB as `ps` samples it, unless it passes
/// [`MOST_TIME`] or [`MOST_MEMORY_KB`]. The output must be short: it is read once the program ends.
pub fn capped(command: &mut Command) -> (Output, u64) {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    let mut peak = 0;
    while child.try_wait().unwrap().is_none() {
        peak = peak.max(resident_kb(&child));
        if peak > MOST_MEMORY_KB || started.elapsed() > MOST_TIME {
            child.kill().unwrap();
            panic!("{command:?} took {peak} KB and {:?}", started.elapsed());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    (child.wait_with_output().unwrap(), peak / 1024)
}

/// The resident memory of `child` in KB; 0 once it has exited.
fn resident_kb(child: &Child) -> u64 {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &child.id().to_string()])
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    text.trim().parse().unwrap_or(0)
}
