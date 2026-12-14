// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_eval::{Evaluator, Value};
use tla_tools_resolve::{DefBody, DefId, ExprKind};

use super::obligations_arms::arm_calls;
use super::{Obligations, internal};
use crate::types::abstract_outcome::AbstractOutcome;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::read_set::ReadSet;
use crate::utils::rewrite::replace_calls;
use crate::utils::search::search;
use crate::{ObligationError, OperatorReport};

impl Obligations<'_> {
    /// The abstracted check of arm `index`: each candidate call checked on its own, then the arm
    /// with the calls replaced by values of their result sets.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn abstracted(&self, index: usize) -> Result<AbstractOutcome, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        let (guard, value) = self.arm_exprs(index)?;
        let spec = self.model.module().spec();
        let mut operators = Vec::new();
        let mut results = Vec::new();
        let mut defs = Vec::new();
        for (def, call) in arm_calls(spec, self.model, &self.node, guard, value) {
            match self.operator(index, def, call)? {
                Ok((report, values)) => {
                    operators.push(report);
                    results.push(values);
                    defs.push(def);
                }
                Err(outcome) => return Ok(outcome),
            }
        }
        let evaluator = self.rewritten(index, &defs)?;
        let (rest, rewritten) = self.rewritten_arm(&evaluator, index, &defs)?;
        let rest_nodes = self.nodes(&rest);
        let combinations = results.iter().fold(1_u128, |size, values| {
            size.saturating_mul(values.len() as u128)
        });
        let product = rest_nodes
            .saturating_mul(combinations)
            .saturating_mul(plan.events.size());
        if product > u128::from(self.settings.budget()) {
            return Ok(AbstractOutcome::OverBudget(product));
        }
        let names: Vec<&str> = operators.iter().map(OperatorReport::operator).collect();
        let count = u64::try_from(rest_nodes.saturating_mul(combinations))
            .map_err(|_| internal(format!("the arm {} has too many nodes", arm.tag())))?;
        let found = search(
            count,
            self.settings.threads(),
            || (),
            |(), at| {
                let at = u128::from(at);
                let node = match self.node(&rest, at % rest_nodes) {
                    Ok(node) => node,
                    Err(error) => return Some(error),
                };
                let Some(values) = pick(&results, at / rest_nodes) else {
                    return Some(internal(format!("no combination {at} of results")));
                };
                self.first_failure(arm, plan, &rewritten, &node, &values, || {
                    describe(&node, &names, &values)
                })
            },
        );
        let failure = match found.failure {
            None => None,
            Some((_, ObligationError::Failed(failure))) => Some(failure),
            Some((_, error)) => return Err(error),
        };
        let checked: u64 = operators.iter().map(OperatorReport::evaluations).sum();
        let evaluations = checked.saturating_add(u64::try_from(product).unwrap_or(u64::MAX));
        Ok(AbstractOutcome::Ran(
            operators,
            evaluations,
            product,
            failure,
        ))
    }

    /// An evaluator over a copy of the specification the checks evaluate in which arm `index`
    /// reads each call of `defs` with `s` alone from a slot of `Step`'s frame, the slots
    /// following its own.
    pub(super) fn rewritten(
        &self,
        index: usize,
        defs: &[DefId],
    ) -> Result<Evaluator, ObligationError> {
        let missing = || internal(format!("arm {} is not part of Step", index + 1));
        let mut spec = self.checked.spec().clone();
        let step = spec.defs.get_mut(self.step.index()).ok_or_else(missing)?;
        let first = step.frame_size;
        step.frame_size += defs.len();
        let DefBody::Expr(body) = &mut step.body else {
            return Err(missing());
        };
        let ExprKind::Case { arms, .. } = &mut body.kind else {
            return Err(missing());
        };
        let (guard, value) = arms.get_mut(index).ok_or_else(missing)?;
        let slots: Vec<(DefId, usize)> = defs.iter().copied().zip(first..).collect();
        replace_calls(guard, &slots);
        replace_calls(value, &slots);
        Ok(self.model.evaluator_over(Arc::new(spec)))
    }

    /// The fields arm `index` still reads with its calls of `defs` replaced, read from the arm as
    /// written, and its evaluator over `evaluator` with a slot per call after `Step`'s own.
    pub(super) fn rewritten_arm(
        &self,
        evaluator: &Evaluator,
        index: usize,
        defs: &[DefId],
    ) -> Result<(Vec<usize>, ArmEvaluator), ObligationError> {
        let missing = || internal(format!("arm {} is not part of Step", index + 1));
        let rest = self.rest_reads(index, defs)?;
        let info = evaluator.spec().def(self.step);
        let DefBody::Expr(body) = &info.body else {
            return Err(missing());
        };
        let ExprKind::Case { arms, .. } = &body.kind else {
            return Err(missing());
        };
        let (_, checked) = arms.get(index).ok_or_else(missing)?;
        let first = info.frame_size - defs.len();
        let arm = ArmEvaluator::new(evaluator, self.step, checked, first).ok_or_else(missing)?;
        Ok((rest, arm))
    }
}

impl Obligations<'_> {
    /// The positions of the fields arm `index` still reads with its calls of `defs` replaced,
    /// read from the arm as written.
    pub(super) fn rest_reads(
        &self,
        index: usize,
        defs: &[DefId],
    ) -> Result<Vec<usize>, ObligationError> {
        let spec = self.model.module().spec();
        let slots: Vec<(DefId, usize)> = defs
            .iter()
            .copied()
            .zip(spec.def(self.step).frame_size..)
            .collect();
        let (guard, value) = self.arm_exprs(index)?;
        let (mut written_guard, mut written_value) = (guard.clone(), value.clone());
        replace_calls(&mut written_guard, &slots);
        replace_calls(&mut written_value, &slots);
        let reads = ReadSet::of(spec, self.model, &self.node, &written_guard).union(ReadSet::of(
            spec,
            self.model,
            &self.node,
            &written_value,
        ));
        Ok(reads.support(self.fields.iter().map(|(name, _)| name.as_str())))
    }
}

/// The values of `results` at the mixed-radix digits of `index`, the first varying fastest.
fn pick(results: &[Vec<Value>], index: u128) -> Option<Vec<Value>> {
    let mut rest = index;
    results
        .iter()
        .map(|values| {
            let radix = values.len().max(1) as u128;
            let value = values.get(usize::try_from(rest % radix).ok()?).cloned();
            rest /= radix;
            value
        })
        .collect()
}

/// `node` with the abstracted operators `names` taking `values`.
fn describe(node: &Value, names: &[&str], values: &[Value]) -> String {
    let taken: Vec<String> = names
        .iter()
        .zip(values)
        .map(|(name, value)| format!("{name}(s) = {value}"))
        .collect();
    format!("{node}, abstracted as {}", taken.join(", "))
}
