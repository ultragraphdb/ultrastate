// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use tla_tools_eval::Value;
use tla_tools_resolve::{DefId, Expr};

use super::{Obligations, internal};
use crate::types::abstract_outcome::AbstractOutcome;
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::read_set::ReadSet;
use crate::utils::search::search;
use crate::{ObligationError, ObligationFailure, ObligationSubject, OperatorReport, Violation};

/// An operator's report and result set, or how its check ended the abstraction.
type Checked = Result<(OperatorReport, Vec<Value>), AbstractOutcome>;

/// Why a worker of an operator's check stopped: how the check ends the abstraction, or an
/// inconsistency of the check.
type Stop = Result<AbstractOutcome, ObligationError>;

impl Obligations<'_> {
    /// The check of the call `call` of `def` in arm `index` on its own, over the fields it
    /// reads: its report and its result set; or the evaluations it needs past the budget, the
    /// operator's name past the result limit, or its failure with the node it fails on.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn operator(
        &self,
        index: usize,
        def: DefId,
        call: &Expr,
    ) -> Result<Checked, ObligationError> {
        let module = self.model.module();
        let reads = ReadSet::of(module.spec(), self.model, &self.node, call);
        let support = reads.support(self.fields.iter().map(|(name, _)| name.as_str()));
        let nodes = self.nodes(&support);
        if nodes > u128::from(self.settings.budget()) {
            return Ok(Err(AbstractOutcome::OverBudget(nodes)));
        }
        let evaluator = ArmEvaluator::new(&self.checked, self.step, self.checked_part(call)?, 0)
            .ok_or_else(|| internal(format!("arm {} is not part of Step", index + 1)))?;
        let operator = module.definition_name(def);
        let (arm, _) = self.arm(index)?;
        let subject = ObligationSubject::Operator {
            operator: operator.to_owned(),
            arm: arm.tag().to_owned(),
        };
        let location = module.definition_location(def);
        let limit = self.settings.result_limit();
        let count = u64::try_from(nodes).unwrap_or(u64::MAX);
        let found = search(count, self.settings.threads(), BTreeMap::new, |seen, at| {
            let node = match self.node(&support, u128::from(at)) {
                Ok(node) => node,
                Err(error) => return Some(Err(error)),
            };
            let stop: Stop = match evaluator.eval(&evaluator.bind(&node, &[]), None) {
                Ok(value) => {
                    let _known = seen.entry(value.to_string()).or_insert(value);
                    if seen.len() <= limit {
                        return None;
                    }
                    Ok(AbstractOutcome::TooManyResults(operator.to_owned()))
                }
                Err(message) => {
                    let violation = Violation::Evaluation(message);
                    let failure = ObligationFailure::new(
                        subject.clone(),
                        location.clone(),
                        &node.to_string(),
                        None,
                        violation,
                    );
                    Ok(AbstractOutcome::OperatorFailed(Box::new(failure), node))
                }
            };
            Some(stop)
        });
        match found.failure {
            Some((_, Ok(outcome))) => return Ok(Err(outcome)),
            Some((_, Err(error))) => return Err(error),
            None => {}
        }
        let mut merged: BTreeMap<String, Value> = BTreeMap::new();
        found
            .states
            .into_iter()
            .for_each(|seen| merged.extend(seen));
        if merged.len() > limit {
            return Ok(Err(AbstractOutcome::TooManyResults(operator.to_owned())));
        }
        let fields = self.field_names(&support);
        let report = OperatorReport::new(operator, fields, count, merged.len());
        Ok(Ok((report, merged.into_values().collect())))
    }
}
