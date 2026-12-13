// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use crate::{ObligationFailure, OperatorReport};

/// How the abstracted check of an arm ended.
pub(crate) enum AbstractOutcome {
    /// An operator's check or the abstracted arm exceeds the budget: the evaluations it needs.
    OverBudget(u128),
    /// The operator has more distinct results than the settings' result limit.
    TooManyResults(String),
    /// An operator fails on its own, on the node given, which may be a false alarm.
    OperatorFailed(Box<ObligationFailure>, Value),
    /// The checks ran: the operators checked on their own, the evaluations run, the operators'
    /// included, the evaluations of the abstracted arm, and its first failure, which may be
    /// spurious.
    Ran(
        Vec<OperatorReport>,
        u64,
        u128,
        Option<Box<ObligationFailure>>,
    ),
}
