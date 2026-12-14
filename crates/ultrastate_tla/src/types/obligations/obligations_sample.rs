// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::{Obligations, internal};
use crate::ObligationError;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::arm_plan::ArmPlan;
use crate::types::rewritten_arm::RewrittenArm;
use crate::types::sampler::Sampler;

impl Obligations<'_> {
    /// One sample of [`Obligations::check_reads`] for the arm `tag`, evaluated by `arm`.
    pub(super) fn sample(
        &self,
        tag: &str,
        plan: &ArmPlan,
        arm: &ArmEvaluator,
        rewrite: Option<&RewrittenArm>,
        kept: &[usize],
        mut sampler: Sampler,
    ) -> Result<(), ObligationError> {
        let (full, other, event) = self.draw_sample(plan, kept, &mut sampler)?;
        let (node, changed) = (self.record(full.clone()), self.record(other.clone()));
        let result = arm.eval(&arm.bind(&node, &[]), Some(&event));
        let changed_result = arm.eval(&arm.bind(&changed, &[]), Some(&event));
        if !self.results_agree(&result, &changed_result, &full, &other) {
            return Err(ObligationError::ReadsIncomplete {
                arm: tag.to_owned(),
                state: node.to_string(),
                changed: changed.to_string(),
                event: event.to_string(),
            });
        }
        match rewrite {
            Some(rewrite) => self.rewrite_agrees(tag, rewrite, &full, &event, &result, sampler),
            None => Ok(()),
        }
    }

    /// The fields of a random whole node, of its copy with the fields outside `kept` drawn
    /// again, and a random event of `plan`, drawn from `sampler` in that order.
    pub(super) fn draw_sample(
        &self,
        plan: &ArmPlan,
        kept: &[usize],
        sampler: &mut Sampler,
    ) -> Result<(Vec<Value>, Vec<Value>, Value), ObligationError> {
        let mut full = Vec::with_capacity(self.fields.len());
        let mut other = Vec::with_capacity(self.fields.len());
        for (position, (_, domain)) in self.fields.iter().enumerate() {
            let value = draw(domain.get(sampler.below(domain.size())))?;
            let changed = if kept.contains(&position) {
                value.clone()
            } else {
                draw(domain.get(sampler.below(domain.size())))?
            };
            full.push(value);
            other.push(changed);
        }
        let event = draw(plan.events.get(sampler.below(plan.events.size())))?;
        Ok((full, other, event))
    }

    /// Whether the calls of `rewrite` keep their values on the node of fields `full` with the
    /// fields they do not read changed, and the rewritten arm, given the calls' values, gives
    /// the arm's `result` on `event`.
    fn rewrite_agrees(
        &self,
        tag: &str,
        rewrite: &RewrittenArm,
        full: &[Value],
        event: &Value,
        result: &Result<Value, String>,
        mut sampler: Sampler,
    ) -> Result<(), ObligationError> {
        let node = self.record(full.to_vec());
        let mut values = Vec::with_capacity(rewrite.calls.len());
        let mut fails = false;
        for (call, support, operator) in &rewrite.calls {
            let mut apart = Vec::with_capacity(full.len());
            for (position, (value, (_, domain))) in full.iter().zip(&self.fields).enumerate() {
                apart.push(if support.contains(&position) {
                    value.clone()
                } else {
                    draw(domain.get(sampler.below(domain.size())))?
                });
            }
            let apart = self.record(apart);
            let value = call.eval(&call.bind(&node, &[]), None);
            let apart_value = call.eval(&call.bind(&apart, &[]), None);
            if !same(&value, &apart_value) {
                return Err(ObligationError::OperatorReadsIncomplete {
                    operator: operator.clone(),
                    arm: tag.to_owned(),
                    state: node.to_string(),
                    changed: apart.to_string(),
                });
            }
            match value {
                Ok(value) => values.push(value),
                Err(_) => fails = true,
            }
        }
        if fails {
            return Ok(());
        }
        let rewritten = rewrite
            .arm
            .eval(&rewrite.arm.bind(&node, &values), Some(event));
        if same(result, &rewritten) {
            return Ok(());
        }
        Err(ObligationError::RewriteDiffers {
            arm: tag.to_owned(),
            state: node.to_string(),
            event: event.to_string(),
        })
    }
}

/// Whether `a` and `b` are equal values or both failures.
fn same(a: &Result<Value, String>, b: &Result<Value, String>) -> bool {
    match (a, b) {
        (Ok(a), Ok(b)) => a.equals(b).unwrap_or(false),
        (Err(_), Err(_)) => true,
        (Ok(_), Err(_)) | (Err(_), Ok(_)) => false,
    }
}

/// The value a domain gave, or the inconsistency of a domain that gave none below its size.
fn draw(value: Option<Value>) -> Result<Value, ObligationError> {
    value.ok_or_else(|| internal("a domain has no value below its size".to_owned()))
}
