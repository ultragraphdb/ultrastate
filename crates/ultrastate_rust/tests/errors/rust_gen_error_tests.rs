// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rust::RustGenError;

#[test]
fn test_error_display_with_and_without_place() {
    let plain = RustGenError::new("missing file");
    assert_eq!(plain.place(), None);
    assert_eq!(plain.reason(), "missing file");
    assert_eq!(plain.to_string(), "missing file");

    let placed = RustGenError::at("Step", "the parameter `bias` is one too many");
    assert_eq!(placed.place(), Some("Step"));
    assert_eq!(
        placed.to_string(),
        "Step: the parameter `bias` is one too many"
    );
}
