// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use crate::types::applied_operator::BoundOperator;
use crate::types::oracle::expect_in;
use crate::{Oracle, OracleError};

/// `Step` on one node, for the events it takes: [`Oracle::step`] with the node's membership in
/// `Node` checked, and the node bound, once.
pub struct NodeSteps<'o> {
    event: &'o Value,
    step: BoundOperator<'o>,
}

impl<'o> NodeSteps<'o> {
    /// `Step` on the node `step` binds, for the events in `event`, the value of `Event`.
    pub(crate) fn new(event: &'o Value, step: BoundOperator<'o>) -> Self {
        Self { event, step }
    }

    /// `Step(node, event)`, as [`Oracle::step`] gives it.
    ///
    /// # Errors
    /// - [`OracleError::Outside`] when `event` is not in `Event`;
    /// - [`OracleError::Evaluation`] when membership or `Step` does not evaluate.
    pub fn step(&self, event: &Value) -> Result<Value, OracleError> {
        expect_in(self.event, "Event", event)?;
        self.step.apply(event)
    }
}

impl Oracle {
    /// `Step` on `node`, for the events it takes.
    ///
    /// # Errors
    /// - [`OracleError::Outside`] when `node` is not in `Node`;
    /// - [`OracleError::Evaluation`] when membership does not evaluate.
    pub fn steps_of(&self, node: &Value) -> Result<NodeSteps<'_>, OracleError> {
        expect_in(&self.node, "Node", node)?;
        Ok(NodeSteps::new(&self.event, self.step.bound(node)?))
    }
}
