// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::Generator;

use crate::utils_tests::synod_model;

fn constant(name: &str) -> String {
    let g = Generator::new(synod_model(), false).generate().unwrap();
    g.constants()
        .iter()
        .find(|(n, _)| n == name)
        .unwrap()
        .1
        .clone()
}

#[test]
fn lists_the_local_events_in_rust_order() {
    let local = constant("LOCAL_EVENT");
    assert!(local.starts_with(
        "/// The values of `LocalEvent` (SynodPriest.tla:54).\npub const LOCAL_EVENT: [Event; 31] = [\n    Event(EventCase::TryNewBallot { b: 0 }),\n    Event(EventCase::TryNewBallot { b: 1 }),\n"
    ), "{local}");
    assert!(
        local.ends_with("    Event(EventCase::Forget),\n];\n"),
        "{local}"
    );
}

#[test]
fn cites_each_constant_by_its_definition_and_line() {
    assert_eq!(
        constant("NO_BALLOT"),
        "/// From `NoBallot` (SynodPriest.tla:28).\npub const NO_BALLOT: i32 = -1;\n"
    );
    assert_eq!(
        constant("PRIEST"),
        "/// The values of `Priest` (SynodPriest.tla:25).\npub const PRIEST: [i32; 3] = [0, 1, 2];\n"
    );
    assert_eq!(
        constant("N"),
        "/// The model's `N` (SynodPriest.tla:20).\npub const N: i32 = 3;\n"
    );
    assert_eq!(
        constant("MAX_BALLOT"),
        "/// The model's `MaxBallot` (SynodPriest.tla:21).\npub const MAX_BALLOT: i32 = 1;\n"
    );
}

#[test]
fn names_the_file_of_the_module_that_defines_step() {
    let g = Generator::new(synod_model(), false).generate().unwrap();
    assert!(
        g.source_file()
            .ends_with("examples/paxos/paxos_simple/spec/SynodPriest.tla"),
        "{}",
        g.source_file().display()
    );
}

#[test]
fn indexes_every_message() {
    let g = Generator::new(synod_model(), false).generate().unwrap();
    let message = g.types().iter().find(|t| t.name() == "Message").unwrap();
    let index = &message
        .impls()
        .iter()
        .find(|(s, _)| s == "index")
        .unwrap()
        .1;
    assert!(index.contains("pub const COUNT: usize = 204;"));
}
