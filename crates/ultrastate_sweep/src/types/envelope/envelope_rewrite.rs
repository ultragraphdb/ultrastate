// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An envelope with its identifiers and message rewritten.

use crate::{Envelope, Id, Rewrite, RewritePlan};

impl<Msg: Rewrite<Id>> Rewrite<Id> for Envelope<Msg> {
    fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
        Envelope::new(
            self.src().rewrite(plan),
            self.dst().rewrite(plan),
            self.msg().rewrite(plan),
        )
    }
}
