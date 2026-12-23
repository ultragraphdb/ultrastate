// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A gate that is ended from outside leaves no process of its jobs. The gate is this test binary,
//! started again to run [`the_gate`] alone.

use std::path::Path;
use std::process::{Child, Command, Stdio};

use ultrastate_receipts::{Caps, Runner};

use crate::utils_tests::processes::{left, shell, wait_for, WRITE_GROUP};
use crate::utils_tests::Scratch;

/// The variable that names the folder of the job, set for the gate alone.
const FOLDER: &str = "ULTRASTATE_TEST_GATE";

/// Runs one job until the process is ended; does nothing in an ordinary run of the tests.
#[test]
fn the_gate() {
    let Some(folder) = std::env::var_os(FOLDER) else {
        return;
    };
    let forks = "sleep 60 & (trap '' TERM INT; sleep 60) &\n";
    let script = format!("trap '' TERM INT\n{forks}{WRITE_GROUP}sleep 60");
    let job = shell(Path::new(&folder), &script);
    let _ended = Runner::new(1, Caps::default()).run(vec![((), job)], |(), _| Ok(Vec::new()));
}

/// The gate, whose job runs in `folder`.
fn start(folder: &Path) -> Child {
    let gate = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "types::gate::runner_parent_tests::the_gate"])
        .env(FOLDER, folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert!(wait_for(20, || folder.join("group").exists()));
    gate
}

/// Whether this process ignores SIGINT, as one that a shell started in the background does; the
/// processes it starts then ignore it too.
fn ignores_sigint() -> bool {
    let done = Command::new("sh")
        .args(["-c", "kill -s INT $$; echo ignored"])
        .output()
        .unwrap();
    !done.stdout.is_empty()
}

/// Ends a gate by `signal` and asserts that its job's group ends too.
fn assert_ends_by(signal: &str) {
    let scratch = Scratch::new();
    let mut gate = start(scratch.root());
    assert!(left(scratch.root()) >= 5, "{}", left(scratch.root()));
    let sent = Command::new("sh")
        .args(["-c", "kill -s \"$1\" \"$2\"", "kill", signal])
        .arg(gate.id().to_string())
        .status()
        .unwrap();
    assert!(sent.success());
    let status = gate.wait().unwrap();
    assert!(!status.success());
    assert!(
        wait_for(10, || left(scratch.root()) == 0),
        "{}",
        left(scratch.root())
    );
}

#[test]
fn a_gate_ended_by_sigkill_leaves_no_process() {
    assert_ends_by("KILL");
}

#[test]
fn a_gate_ended_by_sigint_leaves_no_process() {
    if ignores_sigint() {
        eprintln!("not tested: SIGINT is ignored here");
        return;
    }
    assert_ends_by("INT");
}
