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
        "/// The values of `LocalEvent` (SynodPriest.tla:54).\npub const LOCAL_EVENT: [Event; 31] = [\n    Event::TryNewBallot { b: 0 },\n    Event::TryNewBallot { b: 1 },\n"
    ), "{local}");
    assert!(local.ends_with("    Event::Forget,\n];\n"), "{local}");
}

#[test]
fn cites_each_sentinel_and_domain() {
    assert_eq!(
        constant("NO_BALLOT"),
        "/// From `NO_BALLOT` (SynodPriest.tla:28).\npub const NO_BALLOT: i32 = -1;\n"
    );
    assert_eq!(
        constant("PRIEST"),
        "/// The domain `PRIEST`.\npub const PRIEST: [i32; 3] = [0, 1, 2];\n"
    );
    assert_eq!(
        constant("N"),
        "/// The model's `N`.\npub const N: i32 = 3;\n"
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
