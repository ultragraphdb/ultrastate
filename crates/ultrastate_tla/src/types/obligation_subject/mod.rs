// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod obligation_subject_display;

/// What an obligation is about: an arm of `Step`, by its tag, or an operator an arm calls,
/// checked on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationSubject {
    /// The arm for events tagged with the tag.
    Arm(String),
    /// An operator called with `s` alone, checked over the fields it reads.
    Operator {
        /// The operator's name.
        operator: String,
        /// The tag of the arm that calls it.
        arm: String,
    },
}
