// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What an `EXCEPT` reads of the value it keeps.

use ultrastate_tla::{ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::reads;

/// Every field of `ReadCases`'s `Node`.
pub const ALL: [&str; 7] = ["f", "r", "v", "t", "g", "x", "y"];

#[test]
pub fn a_field_updated_in_part_is_read_unless_its_type_admits_it_part_by_part() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_field_updated_in_part_is_read_unless_its_type_admits_it_part_by_part",
        || {
            let model = fixture_model("ReadCases");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // A function, a record without a sentinel, a tuple, and a function of records.
            for tag in ["PartFunction", "PartRecord", "PartTuple", "Deep"] {
                assert!(reads(&obligations, tag).is_empty(), "{tag}");
                let report = obligations.check_arm(tag).unwrap();
                assert_eq!(report.samples(), 20_000);
            }
            // A record with a sentinel: the slot's other fields decide its membership.
            assert_eq!(reads(&obligations, "PartSentinel"), ["v"]);
            assert!(obligations.check_arm("PartSentinel").is_ok());
            // `@` reads the old value; the new value reads what it reads.
            assert_eq!(reads(&obligations, "At"), ["x"]);
            assert_eq!(reads(&obligations, "Copy"), ["x"]);
            // `s`, held in a record, updated below the record's first level.
            assert_eq!(reads(&obligations, "BoxedUpdate"), ALL);
        },
    );
}
