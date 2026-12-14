// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_eval::Value;

use super::Oracle;
use crate::OracleError;

impl Oracle {
    /// The states that satisfy `Init`, in `tla-rs`'s order, repeats included. A state holds one
    /// value for each variable, in the order of [`Oracle::variables`].
    ///
    /// # Errors
    /// [`OracleError::Evaluation`] when `Init` does not evaluate or leaves a variable unassigned.
    pub fn init_states(&self) -> Result<Vec<Arc<[Value]>>, OracleError> {
        let mut states = Vec::new();
        self.model
            .evaluator()
            .init_states(&[self.init], &mut |state| {
                states.push(state);
                Ok(true)
            })
            .map_err(|error| OracleError::Evaluation {
                definition: "Init".to_owned(),
                arguments: Vec::new(),
                message: error.to_string(),
            })?;
        Ok(states)
    }

    /// The successors of `state` under `Next`, in `tla-rs`'s order, repeats included, as `tla-rs`
    /// counts the states it generates.
    ///
    /// # Errors
    /// - [`OracleError::StateWidth`] when `state` does not hold one value for each variable;
    /// - [`OracleError::Evaluation`] when `Next` does not evaluate in `state` or leaves a
    ///   variable unassigned.
    pub fn successors(&self, state: &[Value]) -> Result<Vec<Arc<[Value]>>, OracleError> {
        if state.len() != self.variables.len() {
            return Err(OracleError::StateWidth {
                expected: self.variables.len(),
                found: state.len(),
            });
        }
        let current: Arc<[Value]> = Arc::from(state);
        let mut successors = Vec::new();
        self.model
            .evaluator()
            .next_states(self.next, &current, &mut |next| {
                successors.push(next);
                Ok(true)
            })
            .map_err(|error| OracleError::Evaluation {
                definition: "Next".to_owned(),
                arguments: state.iter().map(ToString::to_string).collect(),
                message: error.to_string(),
            })?;
        Ok(successors)
    }
}
