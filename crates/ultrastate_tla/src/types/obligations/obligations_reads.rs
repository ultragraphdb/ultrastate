// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_resolve::DefId;
use tla_tools_value::Symbol;

use super::Obligations;
use super::obligations_joint::missing_arm;
use crate::ObligationError;
use crate::utils::agreement::agrees;
use crate::utils::arm_evaluator::ArmEvaluator;
use crate::utils::rewrite::candidates;
use crate::utils::rewritten_arm::RewrittenArm;
use crate::utils::sampler::Sampler;
use crate::utils::search::search;

impl Obligations<'_> {
    /// Checks that the arm `tag` reads no field of `s` outside `fields`: on `samples` random whole
    /// nodes, seeded by `seed`, each with a random event of the tag, changing the other fields
    /// at random must not change the arm's result. The next node agrees when each field is
    /// equal, passed through from its input, or, for a function, agrees key by key. An arm that
    /// calls operators to abstract is also evaluated with the calls replaced by their values,
    /// which must give the arm's own result.
    ///
    /// # Errors
    /// - [`ObligationError::UnknownArm`] or [`ObligationError::UnknownField`] for a tag no arm
    ///   tests or a field `Node` lacks;
    /// - [`ObligationError::ReadsIncomplete`] with the two nodes and the event whose results
    ///   differ;
    /// - [`ObligationError::RewriteDiffers`] when the rewritten arm differs from the arm.
    pub fn check_reads(
        &self,
        tag: &str,
        fields: &[&str],
        samples: u64,
        seed: u64,
    ) -> Result<(), ObligationError> {
        let index = self.arm_position(tag)?;
        let mut kept = Vec::with_capacity(fields.len());
        for name in fields {
            let position = self
                .fields
                .iter()
                .position(|(field, _)| field.as_str() == *name);
            kept.push(position.ok_or_else(|| ObligationError::UnknownField((*name).to_owned()))?);
        }
        let (Some(plan), Some((guard, value))) = (self.plans.get(index), self.arm_exprs(index))
        else {
            return Err(missing_arm(index));
        };
        let arm = ArmEvaluator::new(self.model.evaluator(), self.step, value, 0)
            .ok_or_else(|| missing_arm(index))?;
        let spec = self.model.module().spec();
        let mut defs: Vec<DefId> = Vec::new();
        let mut calls = Vec::new();
        for (def, call) in candidates(spec, guard)
            .into_iter()
            .chain(candidates(spec, value))
        {
            if !defs.contains(&def) {
                defs.push(def);
                calls.push(ArmEvaluator::new(
                    self.model.evaluator(),
                    self.step,
                    call,
                    0,
                ));
            }
        }
        let rewrite = if defs.is_empty() {
            None
        } else {
            let evaluator = self
                .rewritten(index, &defs)
                .ok_or_else(|| missing_arm(index))?;
            let (_, rewritten_arm) = self
                .rewritten_arm(&evaluator, index, defs.len())
                .ok_or_else(|| missing_arm(index))?;
            let calls = calls.into_iter().collect::<Option<Vec<_>>>();
            Some(RewrittenArm {
                arm: rewritten_arm,
                calls: calls.ok_or_else(|| missing_arm(index))?,
            })
        };
        let found = search(
            samples,
            self.settings.threads(),
            || (),
            |(), at| {
                self.sample(
                    tag,
                    plan,
                    &arm,
                    rewrite.as_ref(),
                    &kept,
                    Sampler::new(seed, at),
                )
            },
        );
        found.failure.map_or(Ok(()), |(_, error)| Err(error))
    }

    /// One sample of [`Obligations::check_reads`]: the error it finds, if any.
    fn sample(
        &self,
        tag: &str,
        plan: &crate::utils::arm_plan::ArmPlan,
        arm: &ArmEvaluator,
        rewrite: Option<&RewrittenArm>,
        kept: &[usize],
        mut sampler: Sampler,
    ) -> Option<ObligationError> {
        let mut full = Vec::with_capacity(self.fields.len());
        let mut other = Vec::with_capacity(self.fields.len());
        for (position, (_, domain)) in self.fields.iter().enumerate() {
            let value = domain.get(sampler.below(domain.size()))?;
            let changed = if kept.contains(&position) {
                value.clone()
            } else {
                domain.get(sampler.below(domain.size()))?
            };
            full.push(value);
            other.push(changed);
        }
        let event = plan.events.get(sampler.below(plan.events.size()))?;
        let (node, changed) = (self.record(full.clone()), self.record(other.clone()));
        let result = arm.eval(&arm.bind(&node, &[]), Some(&event));
        let changed_result = arm.eval(&arm.bind(&changed, &[]), Some(&event));
        if !self.results_agree(&result, &changed_result, &full, &other) {
            return Some(ObligationError::ReadsIncomplete {
                arm: tag.to_owned(),
                state: node.to_string(),
                changed: changed.to_string(),
                event: event.to_string(),
            });
        }
        let rewrite = rewrite?;
        let values: Option<Vec<Value>> = rewrite
            .calls
            .iter()
            .map(|call| call.eval(&call.bind(&node, &[]), None).ok())
            .collect();
        let rewritten = rewrite
            .arm
            .eval(&rewrite.arm.bind(&node, &values?), Some(&event));
        let same = match (&result, &rewritten) {
            (Ok(a), Ok(b)) => a.equals(b).unwrap_or(false),
            (Err(_), Err(_)) => true,
            (Ok(_), Err(_)) | (Err(_), Ok(_)) => false,
        };
        (!same).then(|| ObligationError::RewriteDiffers {
            arm: tag.to_owned(),
            state: node.to_string(),
            event: event.to_string(),
        })
    }

    /// Whether the step's results `a` and `b`, from nodes with the fields `in_a` and `in_b`,
    /// agree: both fail, or they send the same messages and their next nodes agree field by
    /// field.
    fn results_agree(
        &self,
        a: &Result<Value, String>,
        b: &Result<Value, String>,
        in_a: &[Value],
        in_b: &[Value],
    ) -> bool {
        let (Ok(a), Ok(b)) = (a, b) else {
            return a.is_err() && b.is_err();
        };
        let part = |value: &Value, name: &str| value.field(Symbol::intern(name)).ok();
        let (Some(node_a), Some(node_b)) = (part(a, "node"), part(b, "node")) else {
            return a.equals(b).unwrap_or(false);
        };
        let same_out = match (part(a, "out"), part(b, "out")) {
            (Some(out_a), Some(out_b)) => out_a.equals(&out_b).unwrap_or(false),
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        };
        same_out
            && self
                .fields
                .iter()
                .zip(in_a.iter().zip(in_b))
                .all(
                    |((name, _), (x, y))| match (node_a.field(*name), node_b.field(*name)) {
                        (Ok(field_a), Ok(field_b)) => agrees(&field_a, &field_b, x, y),
                        (Err(_), Err(_)) => node_a.equals(&node_b).unwrap_or(false),
                        (Ok(_), Err(_)) | (Err(_), Ok(_)) => false,
                    },
                )
    }
}
