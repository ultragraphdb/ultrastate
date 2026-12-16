// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A definition the model configuration replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replacement {
    name: String,
    line: String,
    in_core: bool,
}

impl Replacement {
    /// The replacement of `name`, written `line`, of a definition the core may read when
    /// `in_core`.
    pub(crate) fn new(name: String, line: String, in_core: bool) -> Self {
        Self {
            name,
            line,
            in_core,
        }
    }

    /// The name of the definition replaced.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The replacement as a configuration writes it: `NodeOut <- MCNodeOut`, `Val = {0}`, or
    /// `Ballot <-[Voting] MCBallot` for a definition only an instanced module names.
    #[must_use]
    pub fn line(&self) -> &str {
        &self.line
    }

    /// Whether the generated core may read the definition: the specification's root module names
    /// it, or the node, the cluster or an invariant the core translates reaches it. The others
    /// serve only the claims `tla-rs` alone checks.
    #[must_use]
    pub fn in_core(&self) -> bool {
        self.in_core
    }
}
