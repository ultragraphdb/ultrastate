// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use tla_tools_eval::Value;
use tla_tools_value::{Error, LazyFunc, LazySet};

use crate::types::applied_operator::AppliedOperator;
use crate::{OracleError, TlaModel, ValueKey};

/// The parts the table is split into, so that threads seldom wait for one another.
const SHARDS: usize = 256;

/// `Step` computed by `tla-rs` once for each distinct argument: the value of `Step(s, e)` is
/// kept under `<<s, e>>`, and given again for an argument `tla-rs` finds equal. `Step` reads
/// its arguments alone, so equal arguments have one value. An evaluation that fails is not
/// kept.
pub(crate) struct StepMemo {
    step: AppliedOperator,
    shards: Vec<RwLock<HashMap<ValueKey, Value>>>,
}

impl StepMemo {
    /// The memo of `model`'s `Step`, with nothing computed.
    ///
    /// # Errors
    /// The errors of [`AppliedOperator::new`] on `Step`, and [`OracleError::Arity`] when it does
    /// not take two parameters.
    pub(crate) fn new(model: &TlaModel) -> Result<Self, OracleError> {
        Ok(Self {
            step: AppliedOperator::new(model, "Step")?.with_arity(2)?,
            shards: (0..SHARDS).map(|_| RwLock::default()).collect(),
        })
    }

    /// The memo as the function `[p \in Any |-> Step(p[1], p[2])]`, which `tla-rs` applies.
    pub(crate) fn function(self: &Arc<Self>) -> Value {
        let memo = Arc::clone(self);
        Value::LazyFunc(Arc::new(LazyFunc {
            domain: Value::lazy(LazySet::Any),
            apply: Arc::new(move |pair| memo.step(pair).map_err(Error)),
            source: None,
        }))
    }

    /// The distinct arguments computed.
    pub(crate) fn computed(&self) -> usize {
        let shards = self.shards.iter();
        shards
            .map(|shard| shard.read().unwrap_or_else(PoisonError::into_inner).len())
            .sum()
    }

    /// `Step` on `pair`, the tuple of its two arguments.
    ///
    /// # Errors
    /// A message when `pair` cannot be fingerprinted or `Step` does not evaluate on it.
    fn step(&self, pair: &Value) -> Result<Value, String> {
        let key = ValueKey::new(pair.clone()).map_err(|error| error.to_string())?;
        let shard = usize::try_from(key.fingerprint() % SHARDS as u64).unwrap_or_default();
        let shard = (self.shards.get(shard)).ok_or_else(|| "no such shard".to_owned())?;
        if let Some(known) = (shard.read().unwrap_or_else(PoisonError::into_inner)).get(&key) {
            return Ok(known.clone());
        }
        let Value::Tuple(arguments) = pair else {
            return Err(format!("Step applied to {pair}, not a pair"));
        };
        let value = (self.step.apply(arguments)).map_err(|error| error.to_string())?;
        let mut shard = shard.write().unwrap_or_else(PoisonError::into_inner);
        Ok(shard.entry(key).or_insert(value).clone())
    }
}
