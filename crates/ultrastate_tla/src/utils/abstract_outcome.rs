// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{ObligationFailure, OperatorReport};

/// What the abstracted check of an arm came to.
pub(crate) enum AbstractOutcome {
    /// An operator's check or the abstracted arm exceeds the budget: the evaluations it needs.
    OverBudget(u128),
    /// The checks ran.
    Ran {
        /// The operators checked on their own.
        operators: Vec<OperatorReport>,
        /// The evaluations run, the operators' included.
        evaluations: u64,
        /// The evaluations of the abstracted arm.
        product: u128,
        /// The abstracted arm's first failure, which may be spurious.
        failure: Option<ObligationFailure>,
    },
}
