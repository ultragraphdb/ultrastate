// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls an arm abstracts: calls of module-level operators with `s` alone.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};

#[test]
fn only_module_level_operators_are_abstracted() {
    let _peak_mb = in_own_process(
        module_path!(),
        "only_module_level_operators_are_abstracted",
        || {
            let model = fixture_model("FrameReads");
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let operators: Vec<(&str, &[String])> = obligations
                .arms()
                .iter()
                .map(|arm| (arm.tag(), arm.operators()))
                .collect();
            let get = ["Get".to_owned()];
            let none: &[String] = &[];
            assert_eq!(
                operators,
                [
                    ("UsesE", none),
                    ("UsesBound", none),
                    ("Guarded", &get[..]),
                    ("Unguarded", &get[..]),
                    ("Note", none),
                ]
            );
        },
    );
}
