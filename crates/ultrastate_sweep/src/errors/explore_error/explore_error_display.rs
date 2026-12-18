// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An exploration's error written out.

use crate::ExploreError;
use std::fmt;

impl fmt::Display for ExploreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bounded {
                bound,
                answers,
                report,
            } => write!(
                f,
                "the exploration reached {bound} with states left unexplored, at the answers \
                 {answers:?} ({report})"
            ),
            Self::Broken { property, answers } => write!(
                f,
                "\"{property}\" broken; replay with the answers {answers:?}"
            ),
            Self::Collision {
                digest,
                first,
                second,
            } => write!(
                f,
                "the answers {first:?} and {second:?} reach one digest ({digest:#x}) but their \
                 worlds differ: the digest collides, or leaves out what tells them apart"
            ),
            Self::Diverged {
                digest,
                first,
                second,
                seed,
                at,
            } => {
                write!(
                    f,
                    "the answers {first:?} and {second:?} reach one digest ({digest:#x}) but \
                     differ {at} quiet points later when both are continued with "
                )?;
                match seed {
                    None => f.write_str("every answer 0")?,
                    Some(s) => write!(f, "answers seeded {s}")?,
                }
                f.write_str(": the digest leaves out what tells them apart")
            }
            Self::Nondeterministic {
                answers,
                steps,
                reason,
            } => write!(
                f,
                "the answers {answers:?} over {steps} steps did not run as before: {reason}"
            ),
            Self::NeverReached { case } => write!(f, "no run reached the case \"{case}\""),
            Self::NoArena { reason } => write!(f, "no arena to keep the world in: {reason}"),
            Self::Misbuilt { reason } => write!(f, "the scenario's world is misbuilt: {reason}"),
        }
    }
}
