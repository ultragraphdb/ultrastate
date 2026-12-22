// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Example;

#[test]
fn test_hooks_do_nothing_without_facts() {
    let text = Example::new("crush_plain").text("Crush.v");
    assert!(text.contains("Ltac facts_first := idtac."), "{text}");
    assert!(text.contains("Ltac facts_known := fail."), "{text}");
    assert!(text.contains("Ltac facts_close := fail."), "{text}");
}

#[test]
fn test_facts_bring_their_own_hooks() {
    let text = Example::new("crush_facts")
        .file("Facts.v", "")
        .text("Crush.v");
    assert!(text.contains("Facts"), "{text}");
    assert!(!text.contains("Ltac facts_first"), "{text}");
}
