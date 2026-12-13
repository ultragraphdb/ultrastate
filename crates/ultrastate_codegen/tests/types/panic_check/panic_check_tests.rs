// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::process::Command;

use ultrastate_codegen::{GenError, PanicCheck};

use crate::utils_tests::{committed_crate, fixture, scratch};

/// The target of the boards the generated crates run on.
const THUMB: &str = "thumbv7em-none-eabihf";

#[test]
fn scan_finds_and_demangles_panic_helpers() {
    let bytes = b"\0_ZN4core9panicking5panic17h0123456789abcdefE\0x\0core::panicking::panic_bounds_check\0_ZN4core6option13expect_failed17habcdef0123456789E\0";
    assert_eq!(
        PanicCheck::scan(bytes),
        [
            "core::option::expect_failed",
            "core::panicking::panic",
            "core::panicking::panic_bounds_check"
        ]
    );
}

#[test]
fn scan_passes_an_object_without_panics() {
    assert!(
        PanicCheck::scan(b"\0step\0init_node\0_ZN4core3fmt5write17h0123456789abcdefE\0").is_empty()
    );
    assert_eq!(PanicCheck::scan(b"_ZNbroken_fail"), ["_ZNbroken_fail"]);
    assert_eq!(
        PanicCheck::scan(b"x_ZN4core17unwrap_failed"),
        ["x_ZN4core17unwrap_failed"]
    );
}

#[test]
fn finds_the_bound_check_of_an_index_by_a_plain_integer() {
    let check = PanicCheck::new(&scratch("panic_fixture"));
    let probe = std::fs::read_to_string(fixture("panic_fixture_probe.rs")).unwrap();
    let error = check
        .check(&fixture("panic_fixture.rs"), "panic_fixture", &probe)
        .unwrap_err();
    let GenError::PanicPath { object, helpers } = error else {
        panic!("{error}");
    };
    assert!(
        object.ends_with("panic_fixture_probe-host.o"),
        "{}",
        object.display()
    );
    assert!(
        helpers.iter().any(|h| h.contains("panic_bounds_check")),
        "{helpers:?}"
    );
}

#[test]
fn the_committed_crate_has_no_path_to_a_panic() {
    let check = PanicCheck::new(&scratch("panic_committed"));
    let lib = committed_crate().join("src/lib.rs");
    check
        .check(
            &lib,
            "paxos_single",
            &PanicCheck::node_probe("paxos_single"),
        )
        .unwrap();
}

#[test]
fn the_committed_crate_has_no_path_to_a_panic_on_the_board() {
    let installed = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output();
    let has_thumb = installed.is_ok_and(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .any(|l| l == THUMB)
    });
    assert!(
        has_thumb,
        "the target {THUMB} is not installed, so the crate's build for the board goes unchecked: \
         rustup target add {THUMB}"
    );
    let check = PanicCheck::new(&scratch("panic_thumb")).with_target(THUMB);
    let lib = committed_crate().join("src/lib.rs");
    check
        .check(
            &lib,
            "paxos_single",
            &PanicCheck::node_probe("paxos_single"),
        )
        .unwrap();
}

#[test]
fn reports_a_crate_rustc_rejects() {
    let dir = scratch("panic_broken");
    let lib = dir.join("lib.rs");
    std::fs::write(&lib, "fn (\n").unwrap();
    let error = PanicCheck::new(&dir).check(&lib, "broken", "").unwrap_err();
    assert!(
        matches!(&error, GenError::Io { message, .. } if message.starts_with("rustc does not compile it")),
        "{error}"
    );
}

#[test]
fn the_node_probe_calls_the_node_api() {
    let probe = PanicCheck::node_probe("priest");
    assert!(probe.starts_with(
        "#![no_std]\nuse priest::{init_node, step, Event, Message, Node, NodeOut};\n"
    ));
    assert_eq!(probe.matches("#[inline(never)]").count(), 4);
}

#[test]
fn reports_a_probe_rustc_rejects() {
    let check = PanicCheck::new(&scratch("panic_broken_probe"));
    let error = check
        .check(&fixture("panic_fixture.rs"), "panic_fixture", "fn (\n")
        .unwrap_err();
    assert!(
        matches!(&error, GenError::Io { path, .. } if path.ends_with("panic_fixture_probe.rs")),
        "{error}"
    );
}
