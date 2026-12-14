// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_eval::Value;

use super::Oracle;
use crate::{OracleError, StateSetComparison};

impl Oracle {
    /// `generated`, the successors of `state` a generated cluster computes through α, compared
    /// with `tla-rs`'s successors of `state` under `Next`.
    ///
    /// # Errors
    /// The errors of [`Oracle::successors`], and [`OracleError::Value`] when a state cannot be
    /// fingerprinted.
    pub fn compare_successors(
        &self,
        state: &[Value],
        generated: &[Arc<[Value]>],
    ) -> Result<StateSetComparison, OracleError> {
        StateSetComparison::new(generated, &self.successors(state)?)
    }

    /// `generated`, the initial states of a generated cluster through α, compared with the
    /// states that satisfy `Init`.
    ///
    /// # Errors
    /// The errors of [`Oracle::init_states`], and [`OracleError::Value`] when a state cannot be
    /// fingerprinted.
    pub fn compare_init(
        &self,
        generated: &[Arc<[Value]>],
    ) -> Result<StateSetComparison, OracleError> {
        StateSetComparison::new(generated, &self.init_states()?)
    }
}
