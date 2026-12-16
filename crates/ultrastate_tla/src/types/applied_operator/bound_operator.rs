// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::{Frames, Value};

use super::AppliedOperator;
use crate::OracleError;

/// An operator of two parameters with its first bound.
pub(crate) struct BoundOperator<'o> {
    pub(super) operator: &'o AppliedOperator,
    pub(super) frames: Frames,
    pub(super) first: Value,
}

impl BoundOperator<'_> {
    /// The operator's value on the bound argument and `second`.
    ///
    /// # Errors
    /// [`OracleError::Evaluation`] when `tla-rs` fails to evaluate it.
    pub(crate) fn apply(&self, second: &Value) -> Result<Value, OracleError> {
        let evaluator = &self.operator.evaluator;
        let frames = evaluator.bind(&self.frames, 1, second.clone());
        let args = [self.first.clone(), second.clone()];
        self.operator.value_in(&frames, &args)
    }
}
