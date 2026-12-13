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
    /// `Step` is missing, does not take `(s, e)`, or is not a `CASE`: what is wrong.
    StepShape(String),
    /// An arm does not test `e.tag` against a string literal; an `OTHER` arm counts as one.
    ArmWithoutTag {
        /// The arm's position in the `CASE`, from 1.
        arm: usize,
        /// Where its guard stands.
        location: Location,
    },
    /// Two arms test the same tag.
    TagRepeated(String),
    /// An arm tests a tag `Event` does not hold.
    TagOutsideEvent(String),
    /// `Event` holds a tag no arm tests.
    TagMissing(String),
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
}
