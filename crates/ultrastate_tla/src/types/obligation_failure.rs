// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::{ObligationSubject, Violation};

/// An obligation that fails: the arm or operator, the state and the event it fails on, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationFailure {
    subject: ObligationSubject,
    state: String,
    event: Option<String>,
    violation: Violation,
}

impl ObligationFailure {
    /// The failure of `subject` on `state` and `event`, as `violation`; an operator's check
    /// has no event.
    #[must_use]
    pub fn new(
        subject: ObligationSubject,
        state: &str,
        event: Option<&str>,
        violation: Violation,
    ) -> Self {
        Self {
            subject,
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

impl fmt::Display for ObligationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}\n  s = {}",
            self.subject, self.violation, self.state
        )?;
        match &self.event {
            Some(event) => write!(f, "\n  e = {event}"),
            None => Ok(()),
        }
    }
}
