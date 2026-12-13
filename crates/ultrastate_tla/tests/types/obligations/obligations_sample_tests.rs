// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One sample of the read check: the arm, and each abstracted call with the rewritten arm.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::{reads, synod_model};

#[test]
fn the_calls_and_the_rewritten_arm_agree_with_the_arm() {
    let obligations = Obligations::new(synod_model(), ObligationSettings::new(1)).unwrap();
    let fields = reads(&obligations, "StartPolling");
    obligations
        .check_reads("StartPolling", &fields, 20_000, 7)
        .unwrap();
}

#[test]
fn a_call_that_fails_where_its_arm_does_not_call_it_passes_the_read_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_call_that_fails_where_its_arm_does_not_call_it_passes_the_read_check",
        || {
            let model = fixture_model("FrameReads");
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            // Get fails on x = -1, which Guarded excludes before calling it.
            let fields = reads(&obligations, "Guarded");
            assert_eq!(fields, ["x", "f", "y"]);
            obligations
                .check_reads("Guarded", &fields, 2_000, 3)
                .unwrap();
            assert!(obligations.check_arm("Guarded").is_ok());
        },
    );
}
