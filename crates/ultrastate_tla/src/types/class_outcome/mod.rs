// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

/// What an abstracted arm of `Step` gives for one class of nodes, one value of the fields it
/// reads outside its calls, and one event ([`ArmClasses`](crate::ArmClasses)).
#[derive(Clone, Debug)]
pub struct ClassOutcome {
    result: Value,
    kept: Vec<bool>,
}

impl ClassOutcome {
    pub(crate) fn new(result: Value, kept: Vec<bool>) -> Self {
        Self { result, kept }
    }

    /// The record `[node, out]` `Step` gives, but for the fields of `node` that
    /// [`ClassOutcome::kept`] marks, which hold values of no meaning.
    #[must_use]
    pub fn result(&self) -> &Value {
        &self.result
    }

    /// For each field of `Node`, in order, whether the step keeps the value the node had.
    #[must_use]
    pub fn kept(&self) -> &[bool] {
        &self.kept
    }
}
