// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A sweep error written out.

use crate::SweepError;
use std::fmt;

impl fmt::Display for SweepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SweepError::Bounded { bound, receipt } => {
                write!(f, "the run reached {bound} with states left unvisited ({receipt})")
            }
            SweepError::NoFairBehavior { receipt } => write!(
                f,
                "no behavior of the run is fair: the fairness classes rule out every one ({receipt})"
            ),
            SweepError::FairnessUnderSymmetry => f.write_str(
                "the model declares fairness, which a run with symmetry does not check: \
                 run it without symmetry",
            ),
            SweepError::NotCoverable { property } => write!(
                f,
                "a covering search checks only `always` properties, and \"{property}\" is none"
            ),
            SweepError::FairnessUnderCovering => {
                f.write_str("the model declares fairness, which a covering search does not check")
            }
            SweepError::Running => f.write_str("the run has not been joined"),
            SweepError::Panicked { message } => write!(f, "a thread of the run panicked: {message}"),
            SweepError::Replay { message } => write!(f, "a path did not replay: {message}"),
            SweepError::Discovered {
                property,
                classification,
                path,
            } => write!(f, "unexpected {classification} of \"{property}\": {path}"),
            SweepError::NotDiscovered { property } => {
                write!(f, "no example of \"{property}\" in any state visited")
            }
            SweepError::UnknownProperty { property } => {
                write!(f, "the model has no property \"{property}\"")
            }
            SweepError::InvalidDiscovery {
                property,
                reason,
                found,
            } => write!(
                f,
                "the actions given are no discovery of \"{property}\"{reason}; the run found {found}"
            ),
        }
    }
}
