// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use tla_tools_eval::Value;
use tla_tools_resolve::DefId;

use super::obligations_arms::arm_calls;
use super::{Obligations, internal};
use crate::ObligationError;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::read_set::ReadSet;
use crate::types::representatives::Representatives;
use crate::utils::search::search;

/// The classes of an arm's nodes, the values of its abstracted calls, a failure by its message,
/// and of the fields read both in a call and outside, with the least index of a node of each.
type Least = BTreeMap<Vec<String>, u64>;

impl Obligations<'_> {
    /// The representatives of the classes the abstracted check of arm `index` evaluates. The
    /// nodes vary the fields the arm's abstracted calls read, every other field at its first
    /// value, in the joint check's order. Nodes on which the calls take the same values, a
    /// failure included, and so do the fields the arm reads both in a call and outside, form a
    /// class, which its least node represents; the fields the arm reads only outside the calls
    /// vary over every value.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn representatives(&self, index: usize) -> Result<Representatives, ObligationError> {
        let (defs, evaluators, called) = self.calls(index)?;
        let (shared, free): (Vec<usize>, Vec<usize>) = self
            .rest_reads(index, &defs)?
            .into_iter()
            .partition(|field| called.contains(field));
        let count = u64::try_from(self.nodes(&called))
            .map_err(|_| internal(format!("arm {} has too many nodes", index + 1)))?;
        let found = search(count, self.settings.threads(), Least::new, |least, at| {
            let node = match self.node(&called, u128::from(at)) {
                Ok(node) => node,
                Err(error) => return Some(error),
            };
            let class = self.class_of(&evaluators, &shared, &node);
            let _least = least.entry(class).or_insert(at);
            None
        });
        if let Some((_, error)) = found.failure {
            return Err(error);
        }
        let mut least = Least::new();
        for (class, at) in found.states.into_iter().flatten() {
            let slot = least.entry(class).or_insert(at);
            *slot = (*slot).min(at);
        }
        let mut nodes: Vec<(u128, Vec<String>)> = least
            .into_iter()
            .map(|(class, at)| (u128::from(at), class))
            .collect();
        nodes.sort_unstable();
        Ok(Representatives {
            called,
            shared,
            free,
            nodes,
        })
    }

    /// The calls arm `index` abstracts: their definitions, their evaluators, and the positions
    /// of the fields they read.
    #[expect(clippy::type_complexity, reason = "three parts of one answer")]
    pub(super) fn calls(
        &self,
        index: usize,
    ) -> Result<(Vec<DefId>, Vec<ArmEvaluator>, Vec<usize>), ObligationError> {
        let (guard, value) = self.arm_exprs(index)?;
        let spec = self.model.module().spec();
        let names = || self.fields.iter().map(|(name, _)| name.as_str());
        let (mut defs, mut evaluators, mut called) = (Vec::new(), Vec::new(), Vec::new());
        for (def, call) in arm_calls(spec, self.model, &self.node, guard, value) {
            let evaluator =
                ArmEvaluator::new(&self.checked, self.step, self.checked_part(call)?, 0)
                    .ok_or_else(|| internal(format!("arm {} is not part of Step", index + 1)))?;
            defs.push(def);
            evaluators.push(evaluator);
            called.extend(ReadSet::of(spec, self.model, &self.node, call).support(names()));
        }
        called.sort_unstable();
        called.dedup();
        Ok((defs, evaluators, called))
    }

    /// The class of `node`: the values of `calls` and of the fields at the positions `shared`.
    pub(super) fn class_of(
        &self,
        calls: &[ArmEvaluator],
        shared: &[usize],
        node: &Value,
    ) -> Vec<String> {
        let called = calls
            .iter()
            .map(|call| match call.eval(&call.bind(node, &[]), None) {
                Ok(result) => result.to_string(),
                Err(message) => format!("fails: {message}"),
            });
        let fields = (shared.iter().filter_map(|&at| self.fields.get(at)))
            .filter_map(|(name, _)| node.field(*name).ok())
            .map(|value| value.to_string());
        called.chain(fields).collect()
    }
}
