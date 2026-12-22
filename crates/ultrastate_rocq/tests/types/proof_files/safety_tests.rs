// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Example;

#[test]
fn test_every_property_has_a_theorem_from_its_lemma() {
    let text = Example::new("safety").text("Safety.v");
    for property in ["EndsWithItsTerm", "StandsWhenReady"] {
        assert!(text.contains(&format!("{property}_safe")), "{text}");
        assert!(text.contains(&format!("P_{property} C HA st HR")), "{text}");
    }
}
