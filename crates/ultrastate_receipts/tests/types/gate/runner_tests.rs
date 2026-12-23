// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;
use std::time::{Duration, Instant};

use ultrastate_receipts::{Caps, Job, JobEnd, JobReport, ReceiptError, Runner};

use crate::utils_tests::processes::{left, shell, WRITE_GROUP};
use crate::utils_tests::Scratch;

const ROOMY: Caps = Caps::new(1024, Duration::from_secs(20));

/// A command in which one process holds 16 MiB, and little more, for `seconds`: `dd` reads one block
/// of that size, and waits to write it to a pipe that nobody reads.
fn hold(seconds: u32) -> String {
    format!("dd if=/dev/zero bs=16777216 count=1 2>/dev/null | sleep {seconds}")
}

/// The report of `script` alone under `caps`, after which none of its processes is left.
fn run(folder: &Path, script: &str, caps: Caps) -> JobReport {
    let mut found = Vec::new();
    let job = shell(folder, &format!("{WRITE_GROUP}{script}"));
    Runner::new(1, caps)
        .run(vec![((), job)], |(), report| {
            found.push(report);
            Ok(Vec::new())
        })
        .unwrap();
    assert_eq!(left(folder), 0);
    assert_eq!(found.len(), 1);
    found.remove(0)
}

#[test]
fn a_job_past_the_time_cap() {
    let scratch = Scratch::new();
    let caps = Caps::new(1024, Duration::from_secs(1));
    let report = run(scratch.root(), "echo before; sleep 60; echo after", caps);
    assert_eq!(report.end(), JobEnd::TimeCap);
    assert_eq!(report.output(), b"before\n");
    let time = report.time();
    assert!(
        time >= Duration::from_secs(1) && time < Duration::from_secs(10),
        "{time:?}"
    );
}

#[test]
fn a_job_that_ignores_sigterm() {
    let scratch = Scratch::new();
    let caps = Caps::new(1024, Duration::from_secs(1));
    let script = "trap '' TERM INT HUP; while :; do sleep 1; done";
    assert_eq!(run(scratch.root(), script, caps).end(), JobEnd::TimeCap);
}

#[test]
fn a_job_above_the_memory_cap() {
    let scratch = Scratch::new();
    let caps = Caps::new(12, Duration::from_secs(20));
    let report = run(scratch.root(), &hold(60), caps);
    assert_eq!(report.end(), JobEnd::MemoryCap);
    assert!(report.peak_mb() >= 12, "{}", report.peak_mb());
}

#[test]
fn the_memory_of_all_processes_of_a_job_counts_together() {
    let scratch = Scratch::new();
    let caps = Caps::new(60, Duration::from_secs(20));
    let one = run(scratch.root(), &hold(1), caps);
    assert_eq!(one.end(), JobEnd::Finished(Some(0)), "{} MB", one.peak_mb());
    assert!(one.peak_mb() >= 16, "{} MB", one.peak_mb());
    // The shell that starts them ends, and they hold the memory in the background.
    let six = format!("{} & ", hold(60)).repeat(6) + "wait";
    let report = run(scratch.root(), &six, caps);
    assert_eq!(report.end(), JobEnd::MemoryCap, "{} MB", report.peak_mb());
}

#[test]
fn an_output_without_an_end_counts_as_memory() {
    let scratch = Scratch::new();
    let script = "head -c 40000000 /dev/zero; sleep 60";
    let report = run(
        scratch.root(),
        script,
        Caps::new(30, Duration::from_secs(20)),
    );
    assert_eq!(report.end(), JobEnd::MemoryCap);
}

#[test]
fn no_more_jobs_at_a_time_than_asked_for_and_as_many() {
    for (jobs, wanted) in [(0, 1), (1, 1), (3, 3)] {
        let scratch = Scratch::new();
        // Each job holds a folder while it runs. Once `wanted` jobs started, it prints how many
        // folders there are.
        let script = format!(
            "mkdir run.$$ started.$$; n=0
             while [ $(ls -d started.* | wc -l) -lt {wanted} ] && [ $n -lt 100 ]; do n=$((n+1)); sleep 0.05; done
             sleep 0.2; ls -d run.* 2>/dev/null | wc -l; rmdir run.$$"
        );
        let all: Vec<(usize, Job)> = (0..6)
            .map(|n| (n, shell(scratch.root(), &script)))
            .collect();
        let (mut tags, mut most) = (Vec::new(), 0);
        Runner::new(jobs, ROOMY)
            .run(all, |tag, report| {
                assert!(report.succeeded());
                let printed = String::from_utf8_lossy(report.output()).into_owned();
                most = most.max(printed.trim().parse::<usize>().unwrap());
                tags.push(tag);
                Ok(Vec::new())
            })
            .unwrap();
        tags.sort_unstable();
        assert_eq!(tags, [0, 1, 2, 3, 4, 5]);
        assert_eq!(most, wanted);
    }
}

#[test]
fn the_jobs_a_report_leads_to_run_before_those_that_wait() {
    let scratch = Scratch::new();
    let job = || shell(scratch.root(), "exit 0");
    let mut order = Vec::new();
    Runner::new(1, ROOMY)
        .run(vec![("a", job()), ("b", job())], |tag, _| {
            order.push(tag);
            Ok(if tag == "a" {
                vec![("a1", job()), ("a2", job())]
            } else {
                Vec::new()
            })
        })
        .unwrap();
    assert_eq!(order, ["a", "a1", "a2", "b"]);
    let none: Vec<((), Job)> = Vec::new();
    assert!(Runner::new(1, ROOMY)
        .run(none, |(), _| Ok(Vec::new()))
        .is_ok());
}

#[test]
fn an_error_ends_the_jobs_that_run() {
    let scratch = Scratch::new();
    let long = shell(scratch.root(), &format!("{WRITE_GROUP}sleep 60"));
    // The second job waits until the first one runs.
    let short = shell(scratch.root(), "while [ ! -e group ]; do sleep 0.05; done");
    let started = Instant::now();
    let mut calls = 0;
    let error = Runner::new(2, ROOMY)
        .run(
            vec![(1, long.clone()), (2, short.clone()), (3, short)],
            |_, _| {
                calls += 1;
                Err(ReceiptError::invalid("enough"))
            },
        )
        .unwrap_err();
    assert_eq!((error.to_string().as_str(), calls), ("enough", 1));
    assert_eq!(left(scratch.root()), 0);
    assert!(started.elapsed() < Duration::from_secs(20));
    scratch.remove("group");
    let nowhere = shell(&scratch.root().join("none"), "exit 0");
    let failed = Runner::new(2, ROOMY)
        .run(vec![(1, long), (2, nowhere)], |_, _| Ok(Vec::new()))
        .unwrap_err();
    assert!(matches!(failed, ReceiptError::Io { .. }), "{failed}");
}
