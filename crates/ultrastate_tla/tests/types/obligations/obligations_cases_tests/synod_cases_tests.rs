// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The spike's mutants of the Synod priest, and the priest at larger bounds.

use std::time::{Duration, Instant};

use ultrastate_tla::{ObligationSettings, ObligationSubject, Obligations, Violation};

use crate::process::{failure, in_own_process, synod};

const NO_GUARD: (&str, &str) = (
    "IF s.status = \"trying\" /\\ s.lastTried # NoBallot",
    "IF s.status = \"trying\"",
);
const NO_BALLOT_CASE: (&str, &str) = ("IF mb = NoBallot THEN NoDecree\n      ELSE ", "");
const DECREE_PLUS_ONE: (&str, &str) = ("ELSE MaxVoteDec(s)])", "ELSE MaxVoteDec(s) + 1])");

#[test]
fn a_missing_guard_fails_on_a_node_the_cluster_never_reaches() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_missing_guard_fails_on_a_node_the_cluster_never_reaches",
        || {
            let model = synod("no_guard", &[NO_GUARD], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let failure = failure(obligations.check());
            assert_eq!(
                failure.subject(),
                &ObligationSubject::Arm("SendNextBallot".to_owned())
            );
            // TryNewBallot sets status and lastTried together: no reachable node is trying
            // without a ballot.
            assert!(failure.state().contains("status |-> \"trying\""));
            assert!(failure.state().contains("lastTried |-> -1"));
            assert!(failure.event().unwrap().contains("\"SendNextBallot\""));
            let Violation::MessageOutside { position, message } = failure.violation() else {
                panic!("{failure}")
            };
            assert_eq!(*position, 1);
            assert!(message.contains("b |-> -1"));
        },
    );
}

#[test]
fn max_vote_dec_without_its_no_ballot_case_fails_in_start_polling() {
    let _peak_mb = in_own_process(
        module_path!(),
        "max_vote_dec_without_its_no_ballot_case_fails_in_start_polling",
        || {
            let model = synod("no_ballot_case", &[NO_BALLOT_CASE], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let joint = failure(obligations.check());
            assert_eq!(
                joint.subject(),
                &ObligationSubject::Arm("StartPolling".to_owned())
            );
            assert!(joint.event().unwrap().contains("\"StartPolling\""));
            assert!(joint.state().contains("prevVotes |->"));
            assert!(matches!(joint.violation(), Violation::Evaluation(_)));
            // Abstracted, the operator's own check finds it, over prevVotes alone.
            let settings = ObligationSettings::new(1).with_abstraction_limit(0);
            let abstracted = Obligations::new(&model, settings).unwrap();
            let operator = failure(abstracted.check_arm("StartPolling"));
            assert_eq!(
                operator.subject(),
                &ObligationSubject::Operator {
                    operator: "MaxVoteDec".to_owned(),
                    arm: "StartPolling".to_owned(),
                }
            );
            assert_eq!(operator.event(), None);
            assert!(matches!(operator.violation(), Violation::Evaluation(_)));
        },
    );
}

#[test]
fn a_decree_past_max_vote_dec_fails_and_the_abstraction_confirms_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_decree_past_max_vote_dec_fails_and_the_abstraction_confirms_it",
        || {
            let model = synod("decree_plus_one", &[DECREE_PLUS_ONE], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let joint = failure(obligations.check());
            assert_eq!(
                joint.subject(),
                &ObligationSubject::Arm("StartPolling".to_owned())
            );
            assert!(joint.event().unwrap().contains("\"StartPolling\""));
            assert_eq!(
                joint.violation(),
                &Violation::NodeOutside("its field decree is 2".to_owned())
            );
            // The abstracted arm fails with MaxVoteDec(s) = 1; the joint check reproduces it
            // and reports its own state, which is a node, not a choice of results.
            let settings = ObligationSettings::new(1).with_abstraction_limit(0);
            let abstracted = Obligations::new(&model, settings).unwrap();
            let confirmed = failure(abstracted.check_arm("StartPolling"));
            assert_eq!(confirmed, joint);
            assert!(!confirmed.state().contains("abstracted as"));
        },
    );
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "60 s holds in release only: cargo test --release -p ultrastate_tla --test obligations_cases_tests"
)]
fn the_synod_priest_at_five_priests_finishes_within_a_minute() {
    let peak_mb = in_own_process(
        module_path!(),
        "the_synod_priest_at_five_priests_finishes_within_a_minute",
        || {
            let model = synod("five_priests", &[], 5, 3, 2);
            let started = Instant::now();
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let report = obligations.check().unwrap();
            let elapsed = started.elapsed();
            println!(
                "{} evaluations in {:.2} s",
                report.evaluations(),
                elapsed.as_secs_f64()
            );
            assert!(elapsed < Duration::from_secs(60), "{elapsed:?}");
            let polling = report.arm("StartPolling").unwrap();
            let results: Vec<(&str, usize)> = polling
                .operators()
                .iter()
                .map(|operator| (operator.operator(), operator.results()))
                .collect();
            assert_eq!(results, [("Senders", 32), ("MaxVoteDec", 4)]);
            assert_eq!(polling.operators()[0].evaluations(), 4_084_101);
            assert!(polling.spurious().is_none());
            let abstracted: Vec<&str> = report
                .arms()
                .iter()
                .filter(|arm| arm.is_abstracted())
                .map(|arm| arm.tag())
                .collect();
            assert_eq!(abstracted, ["StartPolling"]);
        },
    );
    // The spike measured 14 MB.
    assert!(peak_mb < 64, "{peak_mb} MB");
}
