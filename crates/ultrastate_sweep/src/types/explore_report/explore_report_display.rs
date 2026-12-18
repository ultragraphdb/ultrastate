// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An exploration's report written out.

use crate::{ExploreReport, Kept};
use std::fmt;

impl fmt::Display for ExploreReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "states={}, events={}, tried={}, steps={}, rerun={}, copies={}, audits={}, \
             recorded={}, answers={}, depth={}, sec={}; within {}; kept {}",
            self.states(),
            self.events(),
            self.tried(),
            self.steps(),
            self.rerun(),
            self.copies(),
            self.audits(),
            self.recorded(),
            self.answers(),
            self.depth(),
            self.elapsed().as_secs(),
            self.bounds(),
            match self.kept() {
                Kept::InArena => "in the arena",
                Kept::ByClone => "by clone",
                Kept::ByReplay => "by replay",
            }
        )
    }
}
