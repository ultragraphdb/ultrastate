// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod value_key_eq;
mod value_key_hash;

use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;

use tla_tools_eval::Value;

use crate::OracleError;

/// A finite value as a hash key: two keys are equal when `tla-rs` finds their values equal, so
/// that `1..2` and `{1, 2}` are one key and records compare field by field, whatever order
/// they were written in. A key hashes by `tla-rs`'s fingerprint of the value, which equal values
/// share; values whose fingerprints collide are told apart by equality.
///
/// A fingerprint is fixed within a process only: strings hash by their place in `tla-rs`'s
/// interner.
///
/// `clippy::mutable_key_type` flags a collection keyed by `ValueKey`, because `Value` holds
/// `tla-rs`'s caches of a lazy set's elements and of a record's written field order. Neither
/// the fingerprint, computed once, nor equality depends on them.
#[derive(Clone, Debug)]
pub struct ValueKey {
    value: Value,
    fingerprint: u64,
}

impl ValueKey {
    /// The key of `value`.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` cannot fingerprint the value, as an infinite set or
    /// a set it cannot sort.
    pub fn new(value: Value) -> Result<Self, OracleError> {
        let mut hasher = DefaultHasher::new();
        value
            .fingerprint(&mut hasher)
            .map_err(|error| OracleError::Value(error.0))?;
        Ok(Self {
            value,
            fingerprint: hasher.finish(),
        })
    }

    /// The key of the state `state`, as the tuple of its variables' values.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` cannot fingerprint a value.
    pub fn of_state(state: &Arc<[Value]>) -> Result<Self, OracleError> {
        Self::new(Value::Tuple(Arc::clone(state)))
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> &Value {
        &self.value
    }

    /// `tla-rs`'s fingerprint of the value.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }
}
