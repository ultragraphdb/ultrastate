// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::obligations_arms::arm_calls;
use super::{Obligations, internal};
use crate::ObligationError;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::read_set::ReadSet;
use crate::types::rewritten_arm::RewrittenArm;
use crate::types::sampler::Sampler;
use crate::utils::agreement::agrees;
use crate::utils::search::search;

impl Obligations<'_> {
    /// Checks that the arm `tag` reads no field of `s` outside `fields`: on `samples` random whole
    /// nodes, seeded by `seed`, each with a random event of the tag, changing the other fields
    /// at random must not change the arm's result. The next node agrees when each field is
    /// equal, passed through from its input, or, for a function, agrees key by key.
    ///
    /// An arm that calls operators to abstract is also checked with the calls replaced by their
    /// values, which must give the arm's own result, and each call is checked the same way over
    /// the fields its own analysis finds: its value, or its failure, must not change. On a node
    /// where a call fails, the rewritten arm, which needs the call's value, is not evaluated:
    /// the operator's own check reports that failure. An arm whose tag has no event passes.
    ///
    /// # Errors
    /// - [`ObligationError::UnknownArm`] or [`ObligationError::UnknownField`] for a tag no arm
    ///   tests or a field `Node` lacks;
    /// - [`ObligationError::ReadsIncomplete`] with the two nodes and the event whose results
    ///   differ, or [`ObligationError::OperatorReadsIncomplete`] for a call;
    /// - [`ObligationError::RewriteDiffers`] when the rewritten arm differs from the arm;
    /// - [`ObligationError::Internal`] on an inconsistency of the check.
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
        self.reads_complete(index, &kept, samples, seed).map(|_| ())
    }

    /// [`Obligations::check_reads`] of arm `index` with the fields at the positions `kept`:
    /// the samples it checked, none for a tag without events.
    pub(super) fn reads_complete(
        &self,
        index: usize,
        kept: &[usize],
        samples: u64,
        seed: u64,
    ) -> Result<u64, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        if plan.events.size() == 0 {
            return Ok(0);
        }
        let evaluator = self.arm_evaluator(index)?;
        let rewrite = self.rewrite(index)?;
        let found = search(
            samples,
            self.settings.threads(),
            || (),
            |(), at| {
                let sampler = Sampler::new(seed, at);
                let sampled =
                    self.sample(arm.tag(), plan, &evaluator, rewrite.as_ref(), kept, sampler);
                sampled.err()
            },
        );
        found.failure.map_or(Ok(samples), |(_, error)| Err(error))
    }

    /// Arm `index` with its calls to abstract replaced, each call with the fields it reads;
    /// `None` when it calls none.
    fn rewrite(&self, index: usize) -> Result<Option<RewrittenArm>, ObligationError> {
        let (guard, value) = self.arm_exprs(index)?;
        let spec = self.model.module().spec();
        let calls = arm_calls(spec, self.model, &self.node, guard, value);
        if calls.is_empty() {
            return Ok(None);
        }
        let mut evaluators = Vec::with_capacity(calls.len());
        for (def, call) in &calls {
            let evaluator =
                ArmEvaluator::new(&self.checked, self.step, self.checked_part(call)?, 0)
                    .ok_or_else(|| internal(format!("arm {} is not part of Step", index + 1)))?;
            let reads = ReadSet::of(spec, self.model, &self.node, call);
            let support = reads.support(self.fields.iter().map(|(name, _)| name.as_str()));
            let operator = self.model.module().definition_name(*def).to_owned();
            evaluators.push((evaluator, support, operator));
        }
        let defs: Vec<_> = calls.iter().map(|(def, _)| *def).collect();
        let evaluator = self.rewritten(index, &defs)?;
        let (_, arm) = self.rewritten_arm(&evaluator, index, &defs)?;
        Ok(Some(RewrittenArm {
            arm,
            calls: evaluators,
        }))
    }

    /// Whether the step's results `a` and `b`, from nodes with the fields `in_a` and `in_b`,
    /// agree: both fail, or they send the same messages and their next nodes agree field by
    /// field.
    pub(super) fn results_agree(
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
