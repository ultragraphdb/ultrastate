// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod obligation_error_display;

use crate::{Location, ObligationFailure, SubsetError};

/// Why the obligations of a node specification stop generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationError {
    /// The types of `Node`, `Event` or `Message` cannot be read, or a type cannot be
    /// enumerated.
    Types(SubsetError),
    /// `Step`, or an operator it reaches, is outside `TLA-core`: the first refusal.
    Subset(SubsetError),
    /// `Step` is missing, does not take `(s, e)`, or is not a `CASE`.
    StepShape {
        /// What is wrong.
        what: String,
        /// Where `Step` stands; `None` when it is missing.
        location: Option<Location>,
    },
    /// An arm does not test `e.tag` against a string literal; an `OTHER` arm counts as one.
    ArmWithoutTag {
        /// The arm's position in the `CASE`, from 1.
        arm: usize,
        /// Where its guard stands.
        location: Location,
    },
    /// Two arms test the same tag.
    TagRepeated {
        /// The tag.
        tag: String,
        /// Where the guard of the second arm that tests it stands.
        location: Location,
    },
    /// An arm tests a tag `Event` does not hold.
    TagOutsideEvent {
        /// The tag.
        tag: String,
        /// Where the arm's guard stands.
        location: Location,
    },
    /// `Event` holds a tag no arm tests.
    TagMissing {
        /// The tag.
        tag: String,
        /// Where `Event`'s variant declares it.
        location: Location,
    },
    /// An obligation fails.
    Failed(Box<ObligationFailure>),
    /// An arm fits neither the joint nor the abstracted check within the budget.
    OverBudget {
        /// The arm's tag.
        arm: String,
        /// The evaluations of its joint check.
        joint: u128,
        /// The evaluations of its abstracted check, if its calls were abstracted.
        abstracted: Option<u128>,
        /// The budget.
        budget: u64,
        /// The failure of the abstracted check the joint check could not confirm.
        unconfirmed: Option<Box<ObligationFailure>>,
    },
    /// An operator of an arm that fits neither check has more distinct results than the limit,
    /// so its calls are not abstracted, and the joint check exceeds the budget.
    TooManyResults {
        /// The arm's tag.
        arm: String,
        /// The operator.
        operator: String,
        /// The most distinct results an operator may have.
        limit: usize,
        /// The evaluations of the arm's joint check.
        joint: u128,
        /// The budget.
        budget: u64,
    },
    /// Changing fields outside an arm's read set changed its result.
    ReadsIncomplete {
        /// The arm's tag.
        arm: String,
        /// The node.
        state: String,
        /// The node with the fields outside the read set changed.
        changed: String,
        /// The event.
        event: String,
    },
    /// Changing fields outside the read set of an operator an arm abstracts changed its value.
    OperatorReadsIncomplete {
        /// The operator.
        operator: String,
        /// The tag of the arm that calls it.
        arm: String,
        /// The node.
        state: String,
        /// The node with the fields outside the operator's read set changed.
        changed: String,
    },
    /// The arm with calls replaced by their values differs from the arm.
    RewriteDiffers {
        /// The arm's tag.
        arm: String,
        /// The node.
        state: String,
        /// The event.
        event: String,
    },
    /// No arm tests the tag.
    UnknownArm(String),
    /// `Node` has no field of the name.
    UnknownField(String),
    /// The check met an inconsistency of its own, such as a domain without a value below its
    /// size: what is wrong.
    Internal(String),
}
