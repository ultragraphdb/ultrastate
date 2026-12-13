// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The parallel search finds the least failing index on any number of workers.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{failure, fixture_model, in_own_process};

#[test]
fn one_worker_visits_every_index() {
    let _peak_mb = in_own_process(module_path!(), "one_worker_visits_every_index", || {
        let model = fixture_model("Enumeration");
        // Odd fails on x = 1 alone, the node at index 1.
        for threads in [1, 2, 3] {
            let settings = ObligationSettings::new(1).with_threads(threads);
            let obligations = Obligations::new(&model, settings).unwrap();
            let odd = failure(obligations.check_arm("Odd"));
            assert!(odd.state().starts_with("[x |-> 1,"), "{threads}: {odd}");
        }
    });
}
