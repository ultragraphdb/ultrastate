// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Every value of a domain is reached: each arm of the fixture fails on one value only.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{failure, fixture_model, in_own_process};

#[test]
fn every_tuple_and_every_event_record_is_listed() {
    let _peak_mb = in_own_process(
        module_path!(),
        "every_tuple_and_every_event_record_is_listed",
        || {
            let model = fixture_model("Enumeration");
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let tuple = failure(obligations.check_arm("Tuple"));
            assert!(tuple.state().ends_with("t |-> <<0, 1>>]"), "{tuple}");
            let pair = failure(obligations.check_arm("Pair"));
            assert_eq!(pair.event(), Some("[tag |-> \"Pair\", a |-> 0, b |-> 1]"));
        },
    );
}
