// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_eval::value::Symbol;

use super::Oracle;
use crate::OracleError;

/// Constructors of the values that sort their parts: records, sets and functions. They are
/// methods of the oracle so that every value is built after the model has set `tla-rs`'s order
/// of strings. Integers, booleans, strings and tuples are `Value::Int`, `Value::Bool`,
/// `Value::str` and `Value::tuple`.
impl Oracle {
    /// The record `[name |-> value, ...]`.
    #[must_use]
    pub fn record(&self, fields: Vec<(&str, Value)>) -> Value {
        Value::record(
            fields
                .into_iter()
                .map(|(name, value)| (Symbol::intern(name), value))
                .collect(),
        )
    }

    /// The set of `elements`.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` refuses the set.
    pub fn set(&self, elements: Vec<Value>) -> Result<Value, OracleError> {
        Value::set(elements).map_err(|error| OracleError::Value(error.0))
    }

    /// The function mapping each key to its value: a tuple when the keys are `1..n`. A repeated
    /// key keeps its first value.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` cannot sort the keys.
    pub fn function(&self, pairs: Vec<(Value, Value)>) -> Result<Value, OracleError> {
        Value::function(pairs).map_err(|error| OracleError::Value(error.0))
    }
}
