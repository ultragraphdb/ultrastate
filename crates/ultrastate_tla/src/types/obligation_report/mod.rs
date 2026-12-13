// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::ArmReport;

/// The obligations of every arm of `Step`, all holding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationReport {
    arms: Vec<ArmReport>,
}

impl ObligationReport {
    /// The report of `arms`, in `Step`'s order.
    #[must_use]
    pub fn new(arms: Vec<ArmReport>) -> Self {
        Self { arms }
    }

    /// Each arm's report, in `Step`'s order.
    #[must_use]
    pub fn arms(&self) -> &[ArmReport] {
        &self.arms
    }

    /// The report of the arm `tag`.
    #[must_use]
    pub fn arm(&self, tag: &str) -> Option<&ArmReport> {
        self.arms.iter().find(|arm| arm.tag() == tag)
    }

    /// The evaluations run over all arms.
    #[must_use]
    pub fn evaluations(&self) -> u64 {
        self.arms.iter().map(ArmReport::evaluations).sum()
    }
}
