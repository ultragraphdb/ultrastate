// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Obligations;
use crate::utils::arm_evaluator::ArmEvaluator;
use crate::utils::search::search;
use crate::{ObligationError, ObligationFailure};

impl Obligations<'_> {
    /// The evaluations of the joint check of arm `index`: every value of the fields it reads
    /// times the events of its tag.
    pub(super) fn joint_product(&self, index: usize) -> u128 {
        self.plans.get(index).map_or(0, |plan| {
            self.nodes(&plan.support).saturating_mul(plan.events.size())
        })
    }

    /// The joint check of arm `index`: the evaluations it ran, or its first failure, the
    /// failure at the least node in the check's order.
    ///
    /// # Errors
    /// The failure inside [`ObligationError::Failed`]; [`ObligationError::StepShape`] if the
    /// arm is not part of `Step`.
    pub(super) fn joint(&self, index: usize) -> Result<u64, ObligationError> {
        let (Some(plan), Some((_, value))) = (self.plans.get(index), self.arm_exprs(index)) else {
            return Err(missing_arm(index));
        };
        let evaluator = ArmEvaluator::new(self.model.evaluator(), self.step, value, 0)
            .ok_or_else(|| missing_arm(index))?;
        let nodes = u64::try_from(self.nodes(&plan.support)).unwrap_or(u64::MAX);
        let found = search(
            nodes,
            self.settings.threads(),
            || (),
            |(), at| {
                let node = self.node(&plan.support, u128::from(at))?;
                self.first_failure(plan, &evaluator, &node, &[], || node.to_string())
            },
        );
        match found.failure {
            Some((_, failure)) => Err(failed(failure)),
            None => Ok(u64::try_from(self.joint_product(index)).unwrap_or(u64::MAX)),
        }
    }
}

/// The error of arm `index` missing from `Step`'s tree.
pub(super) fn missing_arm(index: usize) -> ObligationError {
    ObligationError::StepShape(format!("arm {} is not part of Step", index + 1))
}

/// `failure` as an error.
pub(super) fn failed(failure: ObligationFailure) -> ObligationError {
    ObligationError::Failed(Box::new(failure))
}
