// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use crate::PairKind;

/// A pair of node and event the obligations evaluate `Step`'s arm on, as
/// [`Obligations::visit_pairs`](crate::Obligations::visit_pairs) passes it.
#[derive(Clone, Copy, Debug)]
pub struct AdmittedPair<'p> {
    arm: &'p str,
    kind: PairKind,
    node: &'p Value,
    event: &'p Value,
}

impl<'p> AdmittedPair<'p> {
    /// The pair of `node` and `event`, of the kind `kind`, for the arm `arm`.
    #[must_use]
    pub fn new(arm: &'p str, kind: PairKind, node: &'p Value, event: &'p Value) -> Self {
        Self {
            arm,
            kind,
            node,
            event,
        }
    }

    /// The tag of the arm.
    #[must_use]
    pub fn arm(&self) -> &'p str {
        self.arm
    }

    /// Which evaluation of the obligations the pair comes from.
    #[must_use]
    pub fn kind(&self) -> PairKind {
        self.kind
    }

    /// The node.
    #[must_use]
    pub fn node(&self) -> &'p Value {
        self.node
    }

    /// The event.
    #[must_use]
    pub fn event(&self) -> &'p Value {
        self.event
    }
}
