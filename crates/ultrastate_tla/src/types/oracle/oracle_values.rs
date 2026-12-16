// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::Oracle;
use crate::OracleError;
use crate::utils::symbols::symbol;

/// Constructors of the values that sort their parts: records, sets and functions. They are
/// methods of the oracle so that every value is built after the model has set `tla-rs`'s order
/// of strings. Integers, booleans and tuples are `Value::Int`, `Value::Bool` and
/// `Value::tuple`.
impl Oracle {
    /// The record `[name |-> value, ...]`.
    #[must_use]
    pub fn record(&self, fields: Vec<(&'static str, Value)>) -> Value {
        Value::record(
            fields
                .into_iter()
                .map(|(name, value)| (symbol(name), value))
                .collect(),
        )
    }

    /// The string `text`.
    #[must_use]
    pub fn string(&self, text: &'static str) -> Value {
        Value::Str(symbol(text))
    }

    /// Whether `a` and `b` are equal by `tla-rs`'s equality. Values `tla-rs` cannot compare, as
    /// an integer and a string, are unequal.
    #[must_use]
    pub fn equal(&self, a: &Value, b: &Value) -> bool {
        a.equals(b).unwrap_or(false)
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
