// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a job sees and how its group ends, through the runner.

use std::time::Duration;

use ultrastate_receipts::{Caps, Job, JobEnd, JobReport, Runner};

use crate::utils_tests::processes::{left, shell, WRITE_GROUP};
use crate::utils_tests::Scratch;

/// The report of `job` alone, under caps it does not reach.
fn run(job: Job) -> JobReport {
    let caps = Caps::new(1024, Duration::from_secs(20));
    let mut found = Vec::new();
    Runner::new(1, caps)
        .run(vec![((), job)], |(), report| {
            found.push(report);
            Ok(Vec::new())
        })
        .unwrap();
    assert_eq!(found.len(), 1);
    found.remove(0)
}

#[test]
fn a_command_with_its_status_its_output_and_its_folder() {
    let scratch = Scratch::new();
    let report = run(shell(scratch.root(), "pwd; echo more >&2; exit 7"));
    assert_eq!(report.end(), JobEnd::Finished(Some(7)));
    let wanted = format!("{}\nmore\n", scratch.root().display());
    assert_eq!(String::from_utf8_lossy(report.output()), wanted);
    let words = Job::new("printf", scratch.root()).args(["%s|", "a b", "$HOME", "*", ""]);
    assert_eq!(run(words).output(), b"a b|$HOME|*||");
}

#[test]
fn a_job_has_an_empty_input_and_not_the_gates_pipe() {
    let scratch = Scratch::new();
    let report = run(shell(scratch.root(), "cat; cat <&3 && echo open; exit 0"));
    assert_eq!(report.end(), JobEnd::Finished(Some(0)));
    let printed = String::from_utf8_lossy(report.output()).into_owned();
    assert!(!printed.contains("open"), "{printed}");
}

#[test]
fn a_program_that_does_not_exist_and_a_signal() {
    let scratch = Scratch::new();
    let none = run(Job::new("no-such-program", scratch.root()));
    assert_eq!(none.end(), JobEnd::Finished(Some(127)));
    assert!(String::from_utf8_lossy(none.output()).contains("no-such-program"));
    let killed = run(shell(scratch.root(), "echo status 0; kill -s KILL $$"));
    assert_eq!(killed.end(), JobEnd::Finished(Some(137)));
}

#[test]
fn a_large_output_is_whole() {
    let scratch = Scratch::new();
    let report = run(shell(
        scratch.root(),
        "head -c 20000000 /dev/zero; echo end",
    ));
    assert_eq!(report.end(), JobEnd::Finished(Some(0)));
    assert_eq!(report.output().len(), 20_000_004);
    assert!(report.output().ends_with(b"end\n"));
}

#[test]
fn children_that_outlive_a_job_are_ended() {
    let scratch = Scratch::new();
    let script = format!("{WRITE_GROUP} sleep 60 & (trap '' TERM; sleep 60) & echo done");
    let report = run(shell(scratch.root(), &script));
    assert_eq!(report.end(), JobEnd::Finished(Some(0)));
    assert_eq!(report.output(), b"done\n");
    assert!(report.time() < Duration::from_secs(10));
    assert_eq!(left(scratch.root()), 0);
}

#[test]
fn a_shell_that_something_else_ended() {
    let scratch = Scratch::new();
    let script = format!("{WRITE_GROUP} kill -s KILL $(cat group); sleep 60");
    let report = run(shell(scratch.root(), &script));
    assert_eq!(report.end(), JobEnd::Finished(None));
    assert_eq!(left(scratch.root()), 0);
}
