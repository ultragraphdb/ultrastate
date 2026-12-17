// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What calls read: an operator that passes `s` through, and a function defined in a `LET`.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::reads;

#[test]
pub fn calls_are_followed_into_operators_and_function_definitions() {
    let _peak_mb = in_own_process(
        module_path!(),
        "calls_are_followed_into_operators_and_function_definitions",
        || {
            let model = fixture_model("ReadCases");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // Keep(s) returns s: placed in the result, it is no read, and no operator to
            // abstract.
            assert!(reads(&obligations, "Through").is_empty());
            let through = obligations.arms().iter().find(|arm| arm.tag() == "Through");
            assert!(through.unwrap().operators().is_empty());
            // The function h reads s.x in its body.
            assert_eq!(reads(&obligations, "FunctionDef"), ["x"]);
            for tag in ["Through", "FunctionDef"] {
                assert!(obligations.check_arm(tag).is_ok(), "{tag}");
            }
        },
    );
}
