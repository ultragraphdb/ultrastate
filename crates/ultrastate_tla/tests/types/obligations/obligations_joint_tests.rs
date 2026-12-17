// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The joint check of an arm over every node of the fields it reads.

use ultrastate_tla::{ObligationSettings, ObligationSubject, Obligations, Violation};

use crate::utils_tests::process::{failure, in_own_process, synod};

const NO_GUARD: (&str, &str) = (
    "IF s.status = \"trying\" /\\ s.lastTried # NoBallot",
    "IF s.status = \"trying\"",
);

#[test]
pub fn a_missing_guard_fails_on_a_node_the_cluster_never_reaches() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_missing_guard_fails_on_a_node_the_cluster_never_reaches",
        || {
            let model = synod("no_guard", &[NO_GUARD], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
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
            assert_eq!(failure.location().line(), 108);
            let Violation::MessageOutside { position, message } = failure.violation() else {
                panic!("{failure}")
            };
            assert_eq!(*position, 1);
            assert!(message.contains("b |-> -1"));
        },
    );
}
