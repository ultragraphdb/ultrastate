// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The panic hook runs with the arena off: what it keeps is not overwritten
//! by the worlds explored after it.

use crate::utils_tests::bits_world::{Bits, Panic};
use std::panic::{set_hook, PanicHookInfo};
use std::process::Command;
use std::sync::Mutex;
use ultrastate_sweep::{explore, ExploreError, PANICKED};

/// Set in the child process that runs the test's body.
const CHILD: &str = "ULTRASTATE_SWEEP_HOOK_CHILD";

/// What the hook keeps of each panic: a block filled with the panic's
/// number.
static KEPT: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

/// Keep a block filled with the number of panics so far.
fn keeping_hook(_: &PanicHookInfo<'_>) {
    let mut kept = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let n = kept.len() as u8;
    kept.push(vec![n; 256]);
}

/// The body, in a process of its own: the hook is set before the first
/// exploration, which wraps it.
fn child() {
    set_hook(Box::new(keeping_hook));
    let panicking = Bits {
        panics: Panic::Text,
        ..Bits::new(3)
    };
    let Err(ExploreError::Broken { property, .. }) = explore(&panicking) else {
        panic!("no panic found");
    };
    assert_eq!(property, PANICKED);
    // Worlds explored after the panics, over the memory of the region.
    for _ in 0..3 {
        assert!(explore(&Bits::new(6)).is_ok());
    }
    let kept = KEPT.lock().unwrap();
    assert!(!kept.is_empty(), "the hook ran");
    for (n, block) in kept.iter().enumerate() {
        assert!(block.iter().all(|b| usize::from(*b) == n), "block {n}");
    }
}

#[test]
#[cfg_attr(miri, ignore = "runs a process")]
fn what_the_panic_hook_keeps_outlives_the_worlds_explored_after_it() {
    if std::env::var_os(CHILD).is_some() {
        return child();
    }
    let path = module_path!().split_once("::").map_or("", |(_, rest)| rest);
    let name = format!("{path}::what_the_panic_hook_keeps_outlives_the_worlds_explored_after_it");
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &name, "--test-threads=1", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed"), "{stdout}");
}
