// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! When two step results from nodes that differ in unread fields agree.

use ultrastate_tla::{ObligationError, ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};

#[test]
fn parts_passed_through_agree_and_parts_computed_from_them_do_not() {
    let _peak_mb = in_own_process(
        module_path!(),
        "parts_passed_through_agree_and_parts_computed_from_them_do_not",
        || {
            let model = fixture_model("ReadCases");
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            // The parts an update keeps pass through: tuples, records and functions agree part
            // by part.
            for tag in ["PartTuple", "PartRecord", "PartFunction", "Deep"] {
                obligations.check_reads(tag, &[], 2_000, 11).unwrap();
            }
            // `1 - @` is computed from x.
            let error = obligations.check_reads("At", &[], 2_000, 11).unwrap_err();
            assert!(
                matches!(error, ObligationError::ReadsIncomplete { .. }),
                "{error}"
            );
        },
    );
}
