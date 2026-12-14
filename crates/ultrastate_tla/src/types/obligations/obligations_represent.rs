// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use tla_tools_resolve::DefId;

use super::obligations_arms::arm_calls;
use super::{Obligations, internal};
use crate::ObligationError;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::read_set::ReadSet;
use crate::types::representatives::Representatives;
use crate::utils::search::search;

/// The values of an arm's abstracted calls on a node, a failure by its message, and the least
/// index of a node that gives them, by worker.
type Least = BTreeMap<Vec<String>, u64>;

impl Obligations<'_> {
    /// The representatives of the classes the abstracted check of arm `index` evaluates. The
    /// nodes vary the fields the arm's abstracted calls read, every other field at its first
    /// value, in the joint check's order. For each tuple of the calls' values, a failure
    /// included, that some node gives, the least such node represents the tuple; the fields the
    /// arm reads besides the calls vary over every value.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn representatives(&self, index: usize) -> Result<Representatives, ObligationError> {
        let (guard, value) = self.arm_exprs(index)?;
        let spec = self.model.module().spec();
        let calls = arm_calls(spec, self.model, &self.node, guard, value);
        let names = || self.fields.iter().map(|(name, _)| name.as_str());
        let mut evaluators = Vec::with_capacity(calls.len());
        let mut called = Vec::new();
        for (_, call) in &calls {
            let evaluator =
                ArmEvaluator::new(&self.checked, self.step, self.checked_part(call)?, 0)
                    .ok_or_else(|| internal(format!("arm {} is not part of Step", index + 1)))?;
            evaluators.push(evaluator);
            called.extend(ReadSet::of(spec, self.model, &self.node, call).support(names()));
        }
        called.sort_unstable();
        called.dedup();
        let defs: Vec<DefId> = calls.iter().map(|(def, _)| *def).collect();
        let free = self
            .rest_reads(index, &defs)?
            .into_iter()
            .filter(|field| !called.contains(field))
            .collect();
        let count = u64::try_from(self.nodes(&called))
            .map_err(|_| internal(format!("arm {} has too many nodes", index + 1)))?;
        let found = search(count, self.settings.threads(), Least::new, |least, at| {
            let node = match self.node(&called, u128::from(at)) {
                Ok(node) => node,
                Err(error) => return Some(error),
            };
            let key = evaluators
                .iter()
                .map(|call| match call.eval(&call.bind(&node, &[]), None) {
                    Ok(result) => result.to_string(),
                    Err(message) => format!("fails: {message}"),
                })
                .collect();
            let _least = least.entry(key).or_insert(at);
            None
        });
        if let Some((_, error)) = found.failure {
            return Err(error);
        }
        let mut least = Least::new();
        for (key, at) in found.states.into_iter().flatten() {
            let slot = least.entry(key).or_insert(at);
            *slot = (*slot).min(at);
        }
        let mut nodes: Vec<u128> = least.into_values().map(u128::from).collect();
        nodes.sort_unstable();
        Ok(Representatives {
            called,
            free,
            nodes,
        })
    }
}
