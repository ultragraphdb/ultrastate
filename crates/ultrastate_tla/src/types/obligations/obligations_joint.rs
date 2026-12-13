// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::{Obligations, internal};
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::arm_plan::ArmPlan;
use crate::utils::search::search;
use crate::{ObligationError, ObligationFailure};

impl Obligations<'_> {
    /// The evaluations of the joint check of the arm `plan` describes: every value of the
    /// fields it reads times the events of its tag.
    pub(super) fn joint_product(&self, plan: &ArmPlan) -> u128 {
        self.nodes(&plan.support).saturating_mul(plan.events.size())
    }

    /// The evaluator of arm `index` of `Step` as written, its `EXCEPT`s guarded.
    pub(super) fn arm_evaluator(&self, index: usize) -> Result<ArmEvaluator, ObligationError> {
        let value = self.checked_arm(index)?;
        ArmEvaluator::new(&self.checked, self.step, value, 0)
            .ok_or_else(|| internal(format!("arm {} is not part of Step", index + 1)))
    }

    /// The joint check of arm `index`: the evaluations it ran.
    ///
    /// # Errors
    /// The failure at the least node in the check's order inside [`ObligationError::Failed`];
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn joint(&self, index: usize) -> Result<u64, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        let evaluator = self.arm_evaluator(index)?;
        let nodes = u64::try_from(self.nodes(&plan.support))
            .map_err(|_| internal(format!("the arm {} has too many nodes", arm.tag())))?;
        let found = search(
            nodes,
            self.settings.threads(),
            || (),
            |(), at| match self.node(&plan.support, u128::from(at)) {
                Ok(node) => {
                    self.first_failure(arm, plan, &evaluator, &node, &[], || node.to_string())
                }
                Err(error) => Some(error),
            },
        );
        match found.failure {
            Some((_, error)) => Err(error),
            None => Ok(u64::try_from(self.joint_product(plan)).unwrap_or(u64::MAX)),
        }
    }

    /// The first failure of arm `index`, as written, on `node` over the events of its tag.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn failure_at(
        &self,
        index: usize,
        node: &Value,
    ) -> Result<Option<ObligationFailure>, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        let evaluator = self.arm_evaluator(index)?;
        match self.first_failure(arm, plan, &evaluator, node, &[], || node.to_string()) {
            None => Ok(None),
            Some(ObligationError::Failed(failure)) => Ok(Some(*failure)),
            Some(error) => Err(error),
        }
    }
}
