// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::sync::Arc;

use tla_tools_eval::{Evaluator, Value};
use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};

use super::Obligations;
use super::obligations_joint::{failed, missing_arm};
use crate::utils::abstract_outcome::AbstractOutcome;
use crate::utils::arm_evaluator::ArmEvaluator;
use crate::utils::read_set::ReadSet;
use crate::utils::rewrite::{candidates, replace_calls};
use crate::utils::search::search;
use crate::{ObligationError, ObligationFailure, ObligationSubject, OperatorReport, Violation};

/// An operator's result set, or the evaluations its check would need past the budget.
type Checked = Result<(OperatorReport, Vec<Value>), u128>;

impl Obligations<'_> {
    /// The abstracted check of arm `index`: each candidate call checked on its own, then the arm
    /// with the calls replaced by values of their result sets.
    ///
    /// # Errors
    /// An operator's failure inside [`ObligationError::Failed`].
    pub(super) fn abstracted(&self, index: usize) -> Result<AbstractOutcome, ObligationError> {
        let (Some(plan), Some((guard, value))) = (self.plans.get(index), self.arm_exprs(index))
        else {
            return Err(missing_arm(index));
        };
        let spec = self.model.module().spec();
        let calls: Vec<(DefId, &Expr)> = candidates(spec, guard)
            .into_iter()
            .chain(candidates(spec, value))
            .collect();
        let mut operators = Vec::new();
        let mut results = Vec::new();
        let mut defs = Vec::new();
        for (def, call) in calls {
            if defs.contains(&def) {
                continue;
            }
            match self.operator(index, def, call)? {
                Ok((report, values)) => {
                    operators.push(report);
                    results.push(values);
                    defs.push(def);
                }
                Err(product) => return Ok(AbstractOutcome::OverBudget(product)),
            }
        }
        let evaluator = self
            .rewritten(index, &defs)
            .ok_or_else(|| missing_arm(index))?;
        let Some((rest, arm)) = self.rewritten_arm(&evaluator, index, defs.len()) else {
            return Err(missing_arm(index));
        };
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
        let count = u64::try_from(rest_nodes.saturating_mul(combinations)).unwrap_or(u64::MAX);
        let found = search(
            count,
            self.settings.threads(),
            || (),
            |(), at| {
                let at = u128::from(at);
                let node = self.node(&rest, at % rest_nodes)?;
                let values = pick(&results, at / rest_nodes)?;
                self.first_failure(plan, &arm, &node, &values, || {
                    describe(&node, &names, &values)
                })
            },
        );
        let checked: u64 = operators.iter().map(OperatorReport::evaluations).sum();
        Ok(AbstractOutcome::Ran {
            operators,
            evaluations: checked.saturating_add(u64::try_from(product).unwrap_or(u64::MAX)),
            product,
            failure: found.failure.map(|(_, failure)| failure),
        })
    }

    /// The check of the call `call` of `def` in arm `index` on its own, over the fields it reads:
    /// its report and its result set, or the evaluations it would need past the budget.
    fn operator(&self, index: usize, def: DefId, call: &Expr) -> Result<Checked, ObligationError> {
        let module = self.model.module();
        let reads = ReadSet::of(module.spec(), call);
        let support = reads.support(self.fields.iter().map(|(name, _)| name.as_str()));
        let nodes = self.nodes(&support);
        if nodes > u128::from(self.settings.budget()) {
            return Ok(Err(nodes));
        }
        let evaluator = ArmEvaluator::new(self.model.evaluator(), self.step, call, 0)
            .ok_or_else(|| missing_arm(index))?;
        let operator = module.definition_name(def);
        let arm = self.arms.get(index).map_or("", |arm| arm.tag());
        let count = u64::try_from(nodes).unwrap_or(u64::MAX);
        let found = search(count, self.settings.threads(), BTreeMap::new, |seen, at| {
            let node = self.node(&support, u128::from(at))?;
            match evaluator.eval(&evaluator.bind(&node, &[]), None) {
                Ok(value) => {
                    let _known = seen.entry(value.to_string()).or_insert(value);
                    None
                }
                Err(message) => Some(ObligationFailure::new(
                    ObligationSubject::Operator {
                        operator: operator.to_owned(),
                        arm: arm.to_owned(),
                    },
                    &node.to_string(),
                    None,
                    Violation::Evaluation(message),
                )),
            }
        });
        if let Some((_, failure)) = found.failure {
            return Err(failed(failure));
        }
        let mut merged: BTreeMap<String, Value> = BTreeMap::new();
        found
            .states
            .into_iter()
            .for_each(|seen| merged.extend(seen));
        let fields = self.field_names(&support);
        let report = OperatorReport::new(operator, fields, count, merged.len());
        Ok(Ok((report, merged.into_values().collect())))
    }

    /// An evaluator over a copy of the specification in which arm `index` reads each call of
    /// `defs` with `s` alone from a slot of `Step`'s frame, the slots following its own.
    pub(super) fn rewritten(&self, index: usize, defs: &[DefId]) -> Option<Evaluator> {
        let mut spec = self.model.module().spec().clone();
        let step = spec.defs.get_mut(self.step.index())?;
        let first = step.frame_size;
        step.frame_size += defs.len();
        let DefBody::Expr(body) = &mut step.body else {
            return None;
        };
        let ExprKind::Case { arms, .. } = &mut body.kind else {
            return None;
        };
        let (guard, value) = arms.get_mut(index)?;
        let slots: Vec<(DefId, usize)> = defs.iter().copied().zip(first..).collect();
        replace_calls(guard, &slots);
        replace_calls(value, &slots);
        Some(self.model.evaluator_over(Arc::new(spec)))
    }

    /// The fields the rewritten arm `index` still reads, and its evaluator with `abstracted`
    /// slots after `Step`'s own.
    pub(super) fn rewritten_arm(
        &self,
        evaluator: &Evaluator,
        index: usize,
        abstracted: usize,
    ) -> Option<(Vec<usize>, ArmEvaluator)> {
        let info = evaluator.spec().def(self.step);
        let DefBody::Expr(body) = &info.body else {
            return None;
        };
        let ExprKind::Case { arms, .. } = &body.kind else {
            return None;
        };
        let (guard, value) = arms.get(index)?;
        let spec = evaluator.spec();
        let reads = ReadSet::of(spec, guard).union(ReadSet::of(spec, value));
        let rest = reads.support(self.fields.iter().map(|(name, _)| name.as_str()));
        let first = info.frame_size - abstracted;
        Some((rest, ArmEvaluator::new(evaluator, self.step, value, first)?))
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
