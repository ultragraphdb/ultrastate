// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Commands of the shell as stand-ins for Rocq, and the processes they leave.

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use ultrastate_receipts::Job;

/// The job that runs the shell's `script` in `folder`.
pub fn shell(folder: &Path, script: &str) -> Job {
    Job::new("sh", folder).args(["-c", script])
}

/// Lines of a script that write the number of its process group to the file `group`.
pub const WRITE_GROUP: &str = "ps -o pgid= -p $$ > group.new; mv group.new group\n";

/// How many processes of the group whose number the file `group` in `folder` holds still run.
pub fn left(folder: &Path) -> usize {
    let group = std::fs::read_to_string(folder.join("group")).unwrap();
    let group = group.trim();
    assert!(group.parse::<u32>().unwrap() > 1);
    let done = Command::new("ps")
        .args(["-A", "-o", "pgid=", "-o", "stat="])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout)
        .lines()
        .filter_map(|line| line.trim().split_once(' '))
        .filter(|(each, state)| *each == group && !state.trim().starts_with('Z'))
        .count()
}

/// Waits until `test` holds, at most for `seconds`; whether it did.
pub fn wait_for(seconds: u64, test: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < end {
        if test() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    test()
}
