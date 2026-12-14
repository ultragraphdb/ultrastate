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
        let (generated_keys, generated_order) = keyed(generated)?;
        let (spec_keys, spec_order) = keyed(spec)?;
        let missing = |order: &[(ValueKey, &Arc<[Value]>)], other: &HashSet<ValueKey>| {
            order
                .iter()
                .filter(|(key, _)| !other.contains(key))
                .map(|(_, state)| Arc::clone(state))
                .collect()
        };
        Ok(Self {
            generated: generated.len(),
            generated_distinct: generated_keys.len(),
            spec: spec.len(),
            spec_distinct: spec_keys.len(),
            only_generated: missing(&generated_order, &spec_keys),
            only_spec: missing(&spec_order, &generated_keys),
        })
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

/// The keys of a side's states, and each distinct state with its key in the order first given.
type Keyed<'s> = (HashSet<ValueKey>, Vec<(ValueKey, &'s Arc<[Value]>)>);

/// The keys of `states`, and each distinct state with its key in the order first given.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
fn keyed(states: &[Arc<[Value]>]) -> Result<Keyed<'_>, OracleError> {
    let mut keys = HashSet::new();
    let mut order = Vec::new();
    for state in states {
        let key = ValueKey::new(Value::tuple(state.to_vec()))?;
        if keys.insert(key.clone()) {
            order.push((key, state));
        }
    }
    Ok((keys, order))
}
