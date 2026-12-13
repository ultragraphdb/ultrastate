// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::ObligationFailure;

impl fmt::Display for ObligationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}: {}\n  s = {}",
            self.location, self.subject, self.violation, self.state
        )?;
        match &self.event {
            Some(event) => write!(f, "\n  e = {event}"),
            None => Ok(()),
        }
    }
}
