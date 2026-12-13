// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{ObligationFailure, OperatorReport};

/// How an arm's obligations were checked: the arm's joint product, the evaluations run, the
/// operators abstracted, and an abstracted failure the joint check did not reproduce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmReport {
    tag: String,
    joint: u128,
    evaluations: u64,
    operators: Vec<OperatorReport>,
    spurious: Option<ObligationFailure>,
    samples: u64,
}

impl ArmReport {
    /// The report of the arm `tag`, whose joint check covers `joint` pairs of node and event,
    /// after `evaluations` evaluations, with `operators` abstracted and the failure `spurious`
    /// of the abstraction refuted by the joint check.
    #[must_use]
    pub fn new(
        tag: &str,
        joint: u128,
        evaluations: u64,
        operators: Vec<OperatorReport>,
        spurious: Option<ObligationFailure>,
    ) -> Self {
        Self {
            tag: tag.to_owned(),
            joint,
            evaluations,
            operators,
            spurious,
            samples: 0,
        }
    }

    /// This report, with the arm's read set confirmed on `samples` random nodes.
    #[must_use]
    pub fn with_samples(self, samples: u64) -> Self {
        Self { samples, ..self }
    }

    /// The arm's tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The pairs of node and event the joint check covers: every value of the fields the arm
    /// reads, times the events of its tag.
    #[must_use]
    pub fn joint(&self) -> u128 {
        self.joint
    }

    /// The evaluations run for the arm, its operators' included.
    #[must_use]
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }

    /// The operators abstracted by their result sets; empty when the arm was checked jointly
    /// alone.
    #[must_use]
    pub fn operators(&self) -> &[OperatorReport] {
        &self.operators
    }

    /// Whether the calls were abstracted.
    #[must_use]
    pub fn is_abstracted(&self) -> bool {
        !self.operators.is_empty()
    }

    /// The failure of the abstracted check, or of an abstracted operator on its own, that the
    /// joint check did not reproduce.
    #[must_use]
    pub fn spurious(&self) -> Option<&ObligationFailure> {
        self.spurious.as_ref()
    }

    /// The random nodes on which changing the fields the arm does not read left its result
    /// unchanged; their evaluations are not counted in [`ArmReport::evaluations`].
    #[must_use]
    pub fn samples(&self) -> u64 {
        self.samples
    }
}
