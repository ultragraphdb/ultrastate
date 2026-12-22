// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The report of a covering search written out.

use crate::CoveringReport;
use std::fmt;

/// `names` joined by commas; `none` without one.
fn list(names: impl Iterator<Item = &'static str>) -> String {
    let names: Vec<_> = names.collect();
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

impl<State, Action> fmt::Display for CoveringReport<State, Action> {
    /// The counts, then the properties covered, not covered and violated, each on a line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "kept={}, visited={}, expanded={}, events={}, steps={}, depth={}, sec={}",
            self.kept().len(),
            self.visited(),
            self.expanded(),
            self.receipt().events(),
            self.receipt().steps(),
            self.receipt().depth(),
            self.receipt().elapsed().as_secs()
        )?;
        writeln!(f, "covered: {}", list(self.covered().iter().copied()))?;
        writeln!(
            f,
            "not covered: {}",
            list(self.not_covered().iter().copied())
        )?;
        let violated = self.violations().iter().map(|(name, _)| *name);
        write!(f, "violated: {}", list(violated))
    }
}
