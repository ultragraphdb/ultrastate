// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::Obligations;
use crate::utils::arm_evaluator::ArmEvaluator;
use crate::utils::arm_plan::ArmPlan;
use crate::{ObligationFailure, ObligationSubject, Violation};

impl Obligations<'_> {
    /// How the step's value `result` breaks the obligations; `None` if it keeps them.
    pub(super) fn violation(&self, result: Result<Value, String>) -> Option<Violation> {
        let value = match result {
            Ok(value) => value,
            Err(message) => return Some(Violation::Evaluation(message)),
        };
        let (Ok(node), Ok(out)) = (
            value.field(Symbol::intern("node")),
            value.field(Symbol::intern("out")),
        ) else {
            return Some(Violation::NotAStepResult(value.to_string()));
        };
        let Value::Tuple(messages) = &out else {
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
            .position(|message| !self.admission.admits(&self.message, message))
            .and_then(|index| {
                let message = messages.get(index)?.to_string();
                Some(Violation::MessageOutside {
                    position: index + 1,
                    message,
                })
            })
    }

    /// The first failure of `evaluator` on `node`, with the abstracted calls bound to `values`,
    /// over the events of `plan`; `state` describes the node and the values.
    pub(super) fn first_failure(
        &self,
        plan: &ArmPlan,
        evaluator: &ArmEvaluator,
        node: &Value,
        values: &[Value],
        state: impl Fn() -> String,
    ) -> Option<ObligationFailure> {
        let frames = evaluator.bind(node, values);
        (0..plan.events.size()).find_map(|index| {
            let event = plan.events.get(index)?;
            let violation = self.violation(evaluator.eval(&frames, Some(&event)))?;
            let subject = ObligationSubject::Arm(self.arms.get(plan.index)?.tag().to_owned());
            Some(ObligationFailure::new(
                subject,
                &state(),
                Some(&event.to_string()),
                violation,
            ))
        })
    }
}
