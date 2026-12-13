// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The obligations of the Synod priest at 3 priests, ballots 0–1 and decrees 0–1, in the model
//! `MCSynodCluster.cfg` this process holds.

use ultrastate_tla::{ObligationError, ObligationSettings, Obligations};

use crate::utils_tests::synod_model;

fn synod(settings: ObligationSettings) -> Obligations<'static> {
    Obligations::new(synod_model(), settings).unwrap()
}

/// The fields the arm `tag` reads.
fn reads<'o>(obligations: &'o Obligations<'_>, tag: &str) -> Vec<&'o str> {
    let arm = obligations.arms().iter().find(|arm| arm.tag() == tag);
    arm.unwrap().reads().iter().map(String::as_str).collect()
}

#[test]
fn every_arm_of_the_synod_priest_passes() {
    let report = synod(ObligationSettings::new(1)).check().unwrap();
    assert_eq!(report.arms().len(), 14);
    // The spike's count: 53,419 evaluations over the fields each arm reads.
    assert_eq!(report.evaluations(), 53_419);
    assert!(report.arms().iter().all(|arm| !arm.is_abstracted()));
    let polling = report.arm("StartPolling").unwrap();
    // status (3) times prevVotes (10^3) times the 16 events: 4 quorums times 2 decrees, twice.
    assert_eq!((polling.joint(), polling.evaluations()), (48_000, 48_000));
    assert!(report.arm("Nothing").is_none());
}

#[test]
fn the_arms_follow_the_case_with_their_reads_and_operators() {
    let obligations = synod(ObligationSettings::new(1));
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
    // Blank(s) keeps s by EXCEPT: Forget reads nothing.
    assert!(reads(&obligations, "Forget").is_empty());
    assert_eq!(reads(&obligations, "StartPolling"), ["status", "prevVotes"]);
    let polling = &obligations.arms()[5];
    assert_eq!(polling.operators(), ["Senders", "MaxVoteDec"]);
    assert_eq!(polling.location().line(), 126);
    assert!(obligations.arms()[0].operators().is_empty());
    assert_eq!(obligations.settings().capacity(), 1);
}

#[test]
fn start_polling_abstracted_checks_its_operators_on_their_own() {
    let obligations = synod(ObligationSettings::new(1).with_abstraction_limit(0));
    let report = obligations.check().unwrap();
    // The spike's count with StartPolling's operators abstracted.
    assert_eq!(report.evaluations(), 8_571);
    let polling = report.arm("StartPolling").unwrap();
    let operators: Vec<(&str, &[String], u64, usize)> = polling
        .operators()
        .iter()
        .map(|o| (o.operator(), o.fields(), o.evaluations(), o.results()))
        .collect();
    let prev_votes = ["prevVotes".to_owned()];
    assert_eq!(
        operators,
        [
            ("Senders", &prev_votes[..], 1_000, 8),
            ("MaxVoteDec", &prev_votes[..], 1_000, 3)
        ]
    );
    // status (3) times 8 times 3 results times 16 events, after 2,000 operator evaluations.
    assert_eq!(polling.evaluations(), 2_000 + 3 * 8 * 3 * 16);
    assert!(polling.spurious().is_none());
    let abstracted = report.arms().iter().filter(|arm| arm.is_abstracted());
    assert_eq!(abstracted.count(), 1);
}

#[test]
fn reads_are_complete_on_twenty_thousand_random_nodes_per_arm() {
    let obligations = synod(ObligationSettings::new(1));
    for arm in obligations.arms() {
        let fields: Vec<&str> = arm.reads().iter().map(String::as_str).collect();
        obligations
            .check_reads(arm.tag(), &fields, 20_000, 0x5eed)
            .unwrap();
    }
}

#[test]
fn a_read_removed_by_hand_is_detected() {
    let obligations = synod(ObligationSettings::new(1));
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
fn the_read_check_names_an_unknown_arm_or_field() {
    let obligations = synod(ObligationSettings::new(1));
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
fn one_thread_finds_what_many_find() {
    let one = synod(ObligationSettings::new(1).with_threads(0));
    assert_eq!(one.settings().threads(), 1);
    let report = one.check_arm("StartPolling").unwrap();
    assert_eq!(report.evaluations(), 48_000);
}
