// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod obligation_failure_display;

use crate::{Location, ObligationSubject, Violation};

/// An obligation that fails: the arm or operator, the state and the event it fails on, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationFailure {
    subject: ObligationSubject,
    location: Location,
    state: String,
    event: Option<String>,
    violation: Violation,
}

impl ObligationFailure {
    /// The failure of `subject`, which stands at `location`, on `state` and `event`, as
    /// `violation`; an operator's check has no event.
    #[must_use]
    pub fn new(
        subject: ObligationSubject,
        location: Location,
        state: &str,
        event: Option<&str>,
        violation: Violation,
    ) -> Self {
        Self {
            subject,
            location,
            state: state.to_owned(),
            event: event.map(str::to_owned),
            violation,
        }
    }

    /// The arm or operator that fails.
    #[must_use]
    pub fn subject(&self) -> &ObligationSubject {
        &self.subject
    }

    /// Where the subject stands: the arm's guard, or the operator's definition.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The node it fails on, as `tla-rs` prints it.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }

    /// The event it fails on, as `tla-rs` prints it; `None` for an operator.
    #[must_use]
    pub fn event(&self) -> Option<&str> {
        self.event.as_deref()
    }

    /// How it fails.
    #[must_use]
    pub fn violation(&self) -> &Violation {
        &self.violation
    }
}
