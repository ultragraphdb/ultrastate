// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors a crate's tests plant, held to the crate's lines of `conformance/refused/checks.txt`.
//! The tests of `ultrastate_tla` and `ultrastate_sweep` include this file too.

use std::collections::BTreeSet;
use std::panic::catch_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The threads the planted errors run on.
const THREADS: usize = 4;

/// The check that refuses an error, the error, and the test that plants it and asserts the refusal.
pub type Planted = (&'static str, &'static str, fn());

/// The lines of the crate under test in the list, each its check and its error.
fn listed() -> Vec<(String, String)> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/refused/checks.txt");
    let text = std::fs::read_to_string(file).unwrap();
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, check, error] = fields.as_slice() else {
                panic!("not a crate, a check and an error: {line:?}")
            };
            (*name == env!("CARGO_PKG_NAME")).then(|| ((*check).to_owned(), (*error).to_owned()))
        })
        .collect()
}

/// Panics unless `planted` and the crate's lines name the same errors, each once, and every test
/// of `planted` passes. The message names each difference and each error whose test fails.
pub fn assert_listed_and_refused(planted: &[Planted]) {
    let lines = listed();
    let listed: BTreeSet<(&str, &str)> = lines.iter().map(|(c, e)| (&**c, &**e)).collect();
    let named: BTreeSet<(&str, &str)> = planted.iter().map(|(c, e, _)| (*c, *e)).collect();
    let mut wrong = Vec::new();
    for (check, error) in named.difference(&listed) {
        wrong.push(format!(
            "planted, and no line of checks.txt: {check}: {error}"
        ));
    }
    for (check, error) in listed.difference(&named) {
        wrong.push(format!(
            "a line of checks.txt, and not planted: {check}: {error}"
        ));
    }
    if listed.len() != lines.len() || named.len() != planted.len() {
        wrong.push("an error named twice".to_owned());
    }
    let next = AtomicUsize::new(0);
    let run = || {
        let mut accepted = Vec::new();
        while let Some((check, error, test)) = planted.get(next.fetch_add(1, Ordering::Relaxed)) {
            if catch_unwind(test).is_err() {
                accepted.push(format!(
                    "not refused as its test requires: {check}: {error}"
                ));
            }
        }
        accepted
    };
    std::thread::scope(|scope| {
        let threads = [(); THREADS].map(|()| scope.spawn(run));
        for thread in threads {
            wrong.extend(thread.join().unwrap());
        }
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
