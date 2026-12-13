// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A path written out as its actions.

use crate::Path;
use std::fmt::{self, Debug, Display};

/// The actions, one to a line; those of a loop after a line `Loop:`.
impl<State, Action: Debug> Display for Path<State, Action> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Path[{}]:", self.len())?;
        for (index, (_, action)) in self.steps().iter().enumerate() {
            if self.loop_start() == Some(index) {
                writeln!(f, "Loop:")?;
            }
            writeln!(f, "- {action:?}")?;
        }
        Ok(())
    }
}
