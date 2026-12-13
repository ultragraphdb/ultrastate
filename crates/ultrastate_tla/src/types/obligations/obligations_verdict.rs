// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::{Obligations, internal};
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::arm_plan::ArmPlan;
use crate::{ObligationError, ObligationFailure, ObligationSubject, StepArm, Violation};

impl Obligations<'_> {
    /// How the step's value `result` breaks the obligations; `None` if it keeps them. The value
    /// must be a record of exactly the fields `node` and `out`.
    pub(super) fn violation(&self, result: Result<Value, String>) -> Option<Violation> {
        let value = match result {
            Ok(value) => value,
            Err(message) => return Some(Violation::Evaluation(message)),
        };
        let two_fields = matches!(&value, Value::Func(record) if record.keys.len() == 2);
        let (true, Ok(node), Ok(Value::Tuple(messages))) = (
            two_fields,
            value.field(Symbol::intern("node")),
            value.field(Symbol::intern("out")),
        ) else {
            return Some(Violation::NotAStepResult(value.to_string()));
        };
        if let Some(why) = self.admission.record_outside(&self.node, &node) {
            return Some(Violation::NodeOutside(why));
        }
        if messages.len() > self.settings.capacity() {
            return Some(Violation::TooManyMessages {
                sent: messages.len(),
                capacity: self.settings.capacity(),
            });
        }
        messages
            .iter()
            .enumerate()
            .find(|(_, message)| !self.admission.admits(&self.message, message))
            .map(|(position, message)| Violation::MessageOutside {
                position: position + 1,
                message: message.to_string(),
            })
    }

    /// The first failure of `evaluator`, the arm `arm`, on `node`, with the abstracted calls
    /// bound to `values`, over the events of `plan`: the failure inside
    /// [`ObligationError::Failed`], where `state` describes the node and the values, or
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn first_failure(
        &self,
        arm: &StepArm,
        plan: &ArmPlan,
        evaluator: &ArmEvaluator,
        node: &Value,
        values: &[Value],
        state: impl Fn() -> String,
    ) -> Option<ObligationError> {
        let frames = evaluator.bind(node, values);
        for index in 0..plan.events.size() {
            let Some(event) = plan.events.get(index) else {
                return Some(internal(format!(
                    "the arm {} has no event {index}",
                    arm.tag()
                )));
            };
            if let Some(violation) = self.violation(evaluator.eval(&frames, Some(&event))) {
                return Some(failed(ObligationFailure::new(
                    ObligationSubject::Arm(arm.tag().to_owned()),
                    arm.location().clone(),
                    &state(),
                    Some(&event.to_string()),
                    violation,
                )));
            }
        }
        None
    }
}

/// `failure` as an error.
pub(super) fn failed(failure: ObligationFailure) -> ObligationError {
    ObligationError::Failed(Box::new(failure))
}
