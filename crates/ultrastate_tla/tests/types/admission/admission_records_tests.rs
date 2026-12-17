// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Membership of the next node and the messages sent in their types.

use ultrastate_tla::{ObligationSettings, Obligations, Violation};

use crate::utils_tests::process::{failure, fixture_model, in_own_process};

#[test]
pub fn records_functions_and_sentinels_are_admitted_exactly() {
    let _peak_mb = in_own_process(
        module_path!(),
        "records_functions_and_sentinels_are_admitted_exactly",
        || {
            let model = fixture_model("Admission");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let cases = [
                // A function with fewer keys than its domain.
                ("Few", "its field f is (0 :> 0)"),
                (
                    "Grow",
                    "[f |-> (0 :> 0 @@ 1 :> 0), v |-> [got |-> FALSE, n |-> 0], extra |-> 0] has other fields",
                ),
                // Neither the sentinel nor a record of the set beside it.
                ("NearSentinel", "its field v is [got |-> FALSE, n |-> 1]"),
            ];
            for (tag, why) in cases {
                let outside = failure(obligations.check_arm(tag));
                let expected = Violation::NodeOutside(why.to_owned());
                assert_eq!(outside.violation(), &expected, "{tag}");
            }
            assert!(obligations.check_arm("Sentinel").is_ok());
            let big = failure(obligations.check_arm("BigMessage"));
            let Violation::MessageOutside { position, message } = big.violation() else {
                panic!("{big}")
            };
            assert_eq!(*position, 1);
            assert!(message.contains("c |-> 5"), "{message}");
        },
    );
}
