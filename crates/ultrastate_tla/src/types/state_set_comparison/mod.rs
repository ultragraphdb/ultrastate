// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;
use std::sync::Arc;

use tla_tools_eval::Value;

use crate::{OracleError, ValueKey};

/// Two sets of states compared by `tla-rs`'s equality: the states of a generated cluster,
/// through α, and the states `tla-rs` computes. Each side is counted as given, repeats
/// included, and as a set; the states of either side the other lacks are kept, each once, in
/// the order given.
#[derive(Clone, Debug)]
pub struct StateSetComparison {
    generated: usize,
    generated_distinct: usize,
    spec: usize,
    spec_distinct: usize,
    only_generated: Vec<Arc<[Value]>>,
    only_spec: Vec<Arc<[Value]>>,
}

impl StateSetComparison {
    /// The comparison of `generated` with `spec`, each state one value per variable.
    ///
    /// # Errors
    /// [`OracleError::Value`] when `tla-rs` cannot fingerprint a state.
    pub fn new(generated: &[Arc<[Value]>], spec: &[Arc<[Value]>]) -> Result<Self, OracleError> {
        let keys = |states: &[Arc<[Value]>]| {
            (states.iter().map(ValueKey::of_state)).collect::<Result<Vec<_>, _>>()
        };
        Ok(Self::of_keys(&keys(generated)?, &keys(spec)?))
    }

    /// The comparison of the states whose keys `ValueKey::of_state` gives as `generated` with
    /// those it gives as `spec`.
    #[must_use]
    pub fn of_keys(generated: &[ValueKey], spec: &[ValueKey]) -> Self {
        let (generated_keys, generated_order) = distinct(generated);
        let (spec_keys, spec_order) = distinct(spec);
        Self {
            generated: generated.len(),
            generated_distinct: generated_keys.len(),
            spec: spec.len(),
            spec_distinct: spec_keys.len(),
            only_generated: missing(&generated_order, &spec_keys),
            only_spec: missing(&spec_order, &generated_keys),
        }
    }

    /// Whether the two sets are equal.
    #[must_use]
    pub fn agrees(&self) -> bool {
        self.only_generated.is_empty() && self.only_spec.is_empty()
    }

    /// The generated states, repeats included.
    #[must_use]
    pub fn generated(&self) -> usize {
        self.generated
    }

    /// The distinct generated states.
    #[must_use]
    pub fn generated_distinct(&self) -> usize {
        self.generated_distinct
    }

    /// The states `tla-rs` computed, repeats included.
    #[must_use]
    pub fn spec(&self) -> usize {
        self.spec
    }

    /// The distinct states `tla-rs` computed.
    #[must_use]
    pub fn spec_distinct(&self) -> usize {
        self.spec_distinct
    }

    /// The generated states `tla-rs` did not compute, each once.
    #[must_use]
    pub fn only_generated(&self) -> &[Arc<[Value]>] {
        &self.only_generated
    }

    /// The states `tla-rs` computed that the generated side lacks, each once.
    #[must_use]
    pub fn only_spec(&self) -> &[Arc<[Value]>] {
        &self.only_spec
    }
}

/// The distinct keys of `keys`, as a set and in the order first given.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
fn distinct(keys: &[ValueKey]) -> (HashSet<&ValueKey>, Vec<&ValueKey>) {
    let mut set = HashSet::with_capacity(keys.len());
    let order = keys.iter().filter(|key| set.insert(*key)).collect();
    (set, order)
}

/// The states of `order` whose keys `other` lacks.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
fn missing(order: &[&ValueKey], other: &HashSet<&ValueKey>) -> Vec<Arc<[Value]>> {
    (order.iter())
        .filter(|key| !other.contains(*key))
        .map(|key| {
            if let Value::Tuple(state) = key.value() {
                Arc::clone(state)
            } else {
                Arc::from([key.value().clone()])
            }
        })
        .collect()
}
