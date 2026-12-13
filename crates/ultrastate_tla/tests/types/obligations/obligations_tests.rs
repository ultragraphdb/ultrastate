// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Building the obligations: the arms of the Synod priest at 3 priests, ballots 0–1 and
//! decrees 0–1, in the model `MCSynodCluster.cfg` this process holds, and the specifications
//! refused before any check.

use ultrastate_tla::{
    Location, ObligationError, ObligationSettings, ObligationSubject, Obligations, Refusal,
};

use crate::utils_tests::process::{failure, fixture_model, in_own_process};
use crate::utils_tests::{reads, synod_model};

#[test]
fn the_arms_follow_the_case_with_their_reads_and_operators() {
    let obligations = Obligations::new(synod_model(), ObligationSettings::new()).unwrap();
    let tags: Vec<&str> = obligations.arms().iter().map(|arm| arm.tag()).collect();
    assert_eq!(&tags[..3], ["TryNewBallot", "SendNextBallot", "NextBallot"]);
    assert_eq!(tags.last(), Some(&"Forget"));
    assert_eq!(reads(&obligations, "TryNewBallot"), ["me", "lastTried"]);
    assert_eq!(
        reads(&obligations, "SendNextBallot"),
        ["lastTried", "status"]
    );
    // `!.voters = @ \cup {e.pst}` reads voters through `@`.
    assert_eq!(
        reads(&obligations, "Voted"),
        ["lastTried", "status", "voters"]
    );
    // `!.prevVotes[e.pst] = ...` replaces one entry of a function whole: prevVotes is no read.
    assert_eq!(reads(&obligations, "LastVote"), ["lastTried", "status"]);
    // Blank(s) keeps s by EXCEPT: Forget reads nothing.
    assert!(reads(&obligations, "Forget").is_empty());
    assert_eq!(reads(&obligations, "StartPolling"), ["status", "prevVotes"]);
    let polling = &obligations.arms()[5];
    assert_eq!(polling.operators(), ["Senders", "MaxVoteDec"]);
    assert_eq!(polling.location().line(), 126);
    assert!(obligations.arms()[0].operators().is_empty());
    // No NodeOut: the outbox holds one message.
    assert_eq!(obligations.capacity(), 1);
    assert_eq!(obligations.settings().budget(), 200_000_000);
}

#[test]
fn a_sentinel_on_node_itself_is_refused() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_sentinel_on_node_itself_is_refused",
        || {
            let model = fixture_model("NodeSentinel");
            let Err(ObligationError::Types(error)) =
                Obligations::new(&model, ObligationSettings::new())
            else {
                panic!("NodeSentinel was accepted")
            };
            assert_eq!(
                error.refusal(),
                &Refusal::UnsupportedType(
                    "Node declares the sentinel NoNode: a node is a record of Node's fields"
                        .to_owned()
                )
            );
            assert_eq!(error.location(), Some(&Location::new("NodeSentinel", 6, 1)));
        },
    );
}

#[test]
fn a_step_outside_tla_core_is_refused_before_its_reads_are_walked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_step_outside_tla_core_is_refused_before_its_reads_are_walked",
        || {
            let model = fixture_model("RecursiveStep");
            let Err(ObligationError::Subset(error)) =
                Obligations::new(&model, ObligationSettings::new())
            else {
                panic!("RecursiveStep was accepted")
            };
            assert_eq!(error.refusal(), &Refusal::Recursion("Loop".to_owned()));
            assert_eq!(error.location().unwrap().module(), "RecursiveStep");
        },
    );
}

#[test]
fn every_combination_of_two_read_fields_is_a_node() {
    let _peak_mb = in_own_process(
        module_path!(),
        "every_combination_of_two_read_fields_is_a_node",
        || {
            let model = fixture_model("Enumeration");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let fields = failure(obligations.check_arm("Fields"));
            assert_eq!(
                fields.subject(),
                &ObligationSubject::Arm("Fields".to_owned())
            );
            assert!(fields.state().starts_with("[x |-> 0, y |-> 1,"), "{fields}");
        },
    );
}
