// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sampled check that each arm's read set is complete, on the Synod model this process
//! holds.

use ultrastate_tla::{ObligationError, ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::{reads, synod_model};

fn synod() -> Obligations<'static> {
    Obligations::new(synod_model(), ObligationSettings::new()).unwrap()
}

#[test]
fn reads_are_complete_on_twenty_thousand_random_nodes_per_arm() {
    let obligations = synod();
    for arm in obligations.arms() {
        let fields: Vec<&str> = arm.reads().iter().map(String::as_str).collect();
        obligations
            .check_reads(arm.tag(), &fields, 20_000, 0x5eed)
            .unwrap();
    }
}

#[test]
pub fn a_read_removed_by_hand_is_detected() {
    let obligations = synod();
    let removed = [
        ("SendNextBallot", "lastTried"),
        ("StartPolling", "prevVotes"),
        ("Succeed", "voters"),
    ];
    for (tag, field) in removed {
        let fields: Vec<&str> = reads(&obligations, tag)
            .into_iter()
            .filter(|read| *read != field)
            .collect();
        let error = obligations
            .check_reads(tag, &fields, 20_000, 0x5eed)
            .unwrap_err();
        let ObligationError::ReadsIncomplete { arm, event, .. } = error else {
            panic!("{tag} without {field}: {error}")
        };
        assert_eq!(arm, tag);
        assert!(event.contains(&format!("\"{tag}\"")));
    }
}

#[test]
pub fn an_operator_whose_reads_do_not_decide_its_value_fails_the_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_whose_reads_do_not_decide_its_value_fails_the_check",
        || {
            let model = fixture_model("ImpureCall");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // The arm gives one result whatever the call's value is: only the check of the call
            // on its own sees the value change.
            let Err(ObligationError::OperatorReadsIncomplete { operator, arm, .. }) =
                obligations.check()
            else {
                panic!("ImpureCall holds")
            };
            assert_eq!((operator.as_str(), arm.as_str()), ("Get", "Go"));
        },
    );
}

#[test]
fn the_read_check_names_an_unknown_arm_or_field() {
    let obligations = synod();
    assert_eq!(
        obligations.check_reads("Jump", &[], 1, 0),
        Err(ObligationError::UnknownArm("Jump".to_owned()))
    );
    assert_eq!(
        obligations.check_reads("Forget", &["height"], 1, 0),
        Err(ObligationError::UnknownField("height".to_owned()))
    );
    assert_eq!(
        obligations.check_arm("Jump").unwrap_err(),
        ObligationError::UnknownArm("Jump".to_owned())
    );
}

#[test]
fn the_check_samples_each_read_set_with_its_settings() {
    let settings = ObligationSettings::new().with_samples(10, 1);
    let obligations = Obligations::new(synod_model(), settings).unwrap();
    let report = obligations.check_arm("Voted").unwrap();
    assert_eq!(report.samples(), 10);
}
