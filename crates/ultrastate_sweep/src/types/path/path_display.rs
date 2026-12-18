// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A path written as its actions.

use crate::Path;
use std::fmt::{self, Debug, Display};

/// A heading with the number of actions, then one action to a line; a line `Loop:` before
/// the action at which a loop starts.
impl<State, Action: Debug> Display for Path<State, Action> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Path[{}]:", self.len())?;
        for (at, (_, action)) in self.steps().iter().enumerate() {
            if Some(at) == self.loop_start() {
                f.write_str("Loop:\n")?;
            }
            writeln!(f, "- {action:?}")?;
        }
        Ok(())
    }
}
