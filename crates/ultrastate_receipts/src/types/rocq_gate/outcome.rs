// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Display, Formatter};

use crate::JobEnd;

/// How the check of a claim ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The record holds it, and nothing it rests on changed. Nothing ran.
    Known,
    /// Rocq accepted it, and the record holds it now.
    Proved,
    /// Rocq refused a file of it, or what it proves is not what the gate states; with the reason.
    Refused(String),
    /// Rocq compiled it, but it rests on these axioms or unfinished proofs, which are not listed.
    Open(Vec<String>),
    /// A run took more memory than its cap: whether the claim holds is unknown.
    MemoryCap,
    /// A run took more time than its cap: whether the claim holds is unknown.
    TimeCap,
    /// Nothing decided it, for the reason given: something it needs was not accepted or is missing.
    NotTried(String),
}

impl Outcome {
    /// The outcome of a run that ended by `end` and printed `output`; `None` for one that ended
    /// with the status 0.
    pub(super) fn of_failure(end: JobEnd, output: &str) -> Option<Self> {
        match end {
            JobEnd::Finished(Some(0)) => None,
            JobEnd::Finished(status) => Some(Self::Refused(reason(status, output))),
            JobEnd::MemoryCap => Some(Self::MemoryCap),
            JobEnd::TimeCap => Some(Self::TimeCap),
        }
    }

    /// Whether the claim holds.
    #[must_use]
    pub const fn holds(&self) -> bool {
        matches!(self, Self::Known | Self::Proved)
    }

    /// One word or two for the outcome, without its reason.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Known => "known",
            Self::Proved => "proved",
            Self::Refused(_) => "refused",
            Self::Open(_) => "open",
            Self::MemoryCap => "memory cap",
            Self::TimeCap => "time cap",
            Self::NotTried(_) => "not tried",
        }
    }

    /// Whether this says more of a claim than `other`, the outcome of another attempt: a capped
    /// attempt may prove it at a higher cap, an open one is all but done.
    pub(super) const fn outweighs(&self, other: &Self) -> bool {
        self.weight() > other.weight()
    }

    const fn weight(&self) -> u8 {
        match self {
            Self::NotTried(_) => 0,
            Self::Refused(_) => 1,
            Self::Open(_) => 2,
            Self::MemoryCap | Self::TimeCap => 3,
            Self::Known | Self::Proved => 4,
        }
    }
}

impl Display for Outcome {
    /// The label, and the reason where there is one.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())?;
        match self {
            Self::Refused(why) | Self::NotTried(why) => write!(f, ": {why}"),
            Self::Open(axioms) => write!(f, ": it rests on {}", axioms.join(", ")),
            Self::MemoryCap | Self::TimeCap => f.write_str(": unknown whether it holds"),
            Self::Known | Self::Proved => Ok(()),
        }
    }
}

/// The error in what Rocq printed before it ended with `status`, on one line of 400 characters at
/// most.
fn reason(status: Option<i32>, output: &str) -> String {
    let from = output.rfind("Error:").map_or(0, |at| at + "Error:".len());
    let words: Vec<&str> = output[from..].split_whitespace().collect();
    if words.is_empty() {
        return match status {
            Some(status) => format!("rocq ended with the status {status} and printed nothing"),
            None => "something other than the gate ended rocq".to_owned(),
        };
    }
    words.join(" ").chars().take(400).collect()
}
