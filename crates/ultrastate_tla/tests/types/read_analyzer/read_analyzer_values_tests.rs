// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What placing `s` in a value reads.

use ultrastate_tla::{ObligationSettings, Obligations};

use super::read_analyzer_except_tests::ALL;
use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::reads;

#[test]
pub fn s_placed_in_a_value_the_arm_reads_is_read_whole() {
    let _peak_mb = in_own_process(
        module_path!(),
        "s_placed_in_a_value_the_arm_reads_is_read_whole",
        || {
            let model = fixture_model("ReadCases");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // In an update of a field, in a record read through, in a tuple.
            for tag in ["PlacedInUpdate", "Boxed", "Tupled"] {
                assert_eq!(reads(&obligations, tag), ALL, "{tag}");
            }
            // A constant reads nothing.
            assert!(reads(&obligations, "Constant").is_empty());
            assert!(obligations.check_arm("Constant").is_ok());
        },
    );
}
