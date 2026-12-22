// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A sweep error written out.

use std::error::Error;
use std::time::Duration;
use ultrastate_sweep::{Bound, DiscoveryClassification, Receipt, SweepError};

#[test]
fn each_error_says_what_failed() {
    let receipt = Receipt::new(1, 2, 3, 4, Duration::ZERO);
    let cases = [
        (
            SweepError::Bounded {
                bound: Bound::States(1),
                receipt,
            },
            "the run reached the bound of 1 states with states left unvisited \
             (states=1, events=2, steps=3, depth=4, sec=0)",
        ),
        (
            SweepError::NoFairBehavior { receipt },
            "no behavior of the run is fair: the fairness classes rule out every one \
             (states=1, events=2, steps=3, depth=4, sec=0)",
        ),
        (
            SweepError::FairnessUnderSymmetry,
            "the model declares fairness, which a run with symmetry does not check: \
             run it without symmetry",
        ),
        (
            SweepError::NotCoverable { property: "p" },
            "a covering search checks only `always` properties, and \"p\" is none",
        ),
        (
            SweepError::FairnessUnderCovering,
            "the model declares fairness, which a covering search does not check",
        ),
        (SweepError::Running, "the run has not been joined"),
        (
            SweepError::Panicked {
                message: "boom".to_owned(),
            },
            "a thread of the run panicked: boom",
        ),
        (
            SweepError::Replay {
                message: "no action".to_owned(),
            },
            "a path did not replay: no action",
        ),
        (
            SweepError::Discovered {
                property: "p",
                classification: DiscoveryClassification::Counterexample,
                path: "Path[0]:\n".to_owned(),
            },
            "unexpected counterexample of \"p\": Path[0]:\n",
        ),
        (
            SweepError::NotDiscovered { property: "p" },
            "no example of \"p\" in any state visited",
        ),
        (
            SweepError::UnknownProperty { property: "p" },
            "the model has no property \"p\"",
        ),
        (
            SweepError::InvalidDiscovery {
                property: "p",
                reason: " (why)".to_owned(),
                found: "[1]".to_owned(),
            },
            "the actions given are no discovery of \"p\" (why); the run found [1]",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none());
    }
}
