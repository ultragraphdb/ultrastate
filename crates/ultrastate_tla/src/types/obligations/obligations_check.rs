// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Obligations;
use super::obligations_verdict::failed;
use crate::types::abstract_outcome::AbstractOutcome;
use crate::{ArmReport, ObligationError, ObligationFailure, ObligationReport};

impl Obligations<'_> {
    /// Checks every arm's obligations, in `Step`'s order, and stops at the first that fails.
    ///
    /// # Errors
    /// - [`ObligationError::Failed`] with the arm, the state and the event of the first
    ///   failure;
    /// - [`ObligationError::OverBudget`] or [`ObligationError::TooManyResults`] when an arm fits
    ///   neither the joint nor the abstracted check, with the failure the joint check could
    ///   not confirm;
    /// - [`ObligationError::ReadsIncomplete`], [`ObligationError::OperatorReadsIncomplete`] or
    ///   [`ObligationError::RewriteDiffers`] when the read sets fail their sampled check, which
    ///   runs on every arm that passes;
    /// - [`ObligationError::Internal`] when the check meets an inconsistency of its own.
    pub fn check(&self) -> Result<ObligationReport, ObligationError> {
        let arms = (0..self.arms.len()).map(|index| self.check_at(index));
        Ok(ObligationReport::new(arms.collect::<Result<_, _>>()?))
    }

    /// Checks the obligations of the arm `tag` alone.
    ///
    /// # Errors
    /// [`ObligationError::UnknownArm`] if no arm tests `tag`; otherwise as
    /// [`Obligations::check`].
    pub fn check_arm(&self, tag: &str) -> Result<ArmReport, ObligationError> {
        self.check_at(self.arm_position(tag)?)
    }

    /// The obligations of arm `index`: vacuous when its tag has no event; jointly when the
    /// joint check is within the abstraction limit or the arm calls no operator to abstract;
    /// abstracted otherwise. Then the sampled check of its read set.
    pub(super) fn check_at(&self, index: usize) -> Result<ArmReport, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        if plan.events.size() == 0 {
            return Ok(ArmReport::new(arm.tag(), 0, 0, Vec::new(), None));
        }
        let joint = self.joint_product(plan);
        let report = if joint <= u128::from(self.settings.abstraction_limit())
            || arm.operators().is_empty()
        {
            let evaluations = self.joint_within_budget(index, None, None)?;
            ArmReport::new(arm.tag(), joint, evaluations, Vec::new(), None)
        } else {
            self.abstracted_report(index, joint)?
        };
        let (samples, seed) = (self.settings.samples(), self.settings.seed());
        let sampled = self.reads_complete(index, &plan.support, samples, seed)?;
        Ok(report.with_samples(sampled))
    }

    /// The abstracted check of arm `index`, whose joint check runs `joint` evaluations. A
    /// failure of the abstraction, or of an operator on its own, is confirmed by the joint
    /// check within the budget; past it, an operator's failure is confirmed by the arm on the
    /// operator's failing node, and is otherwise unconfirmed.
    fn abstracted_report(&self, index: usize, joint: u128) -> Result<ArmReport, ObligationError> {
        let (arm, _) = self.arm(index)?;
        let tag = arm.tag();
        let fits = joint <= u128::from(self.settings.budget());
        match self.abstracted(index)? {
            AbstractOutcome::OverBudget(product) => {
                let evaluations = self.joint_within_budget(index, Some(product), None)?;
                Ok(ArmReport::new(tag, joint, evaluations, Vec::new(), None))
            }
            AbstractOutcome::TooManyResults(_) if fits => Ok(ArmReport::new(
                tag,
                joint,
                self.joint(index)?,
                Vec::new(),
                None,
            )),
            AbstractOutcome::TooManyResults(operator) => Err(ObligationError::TooManyResults {
                arm: tag.to_owned(),
                operator,
                limit: self.settings.result_limit(),
                joint,
                budget: self.settings.budget(),
            }),
            AbstractOutcome::OperatorFailed(failure, _) if fits => {
                let evaluations = self.joint(index)?;
                Ok(ArmReport::new(
                    tag,
                    joint,
                    evaluations,
                    Vec::new(),
                    Some(*failure),
                ))
            }
            AbstractOutcome::OperatorFailed(failure, node) => {
                match self.failure_at(index, &node)? {
                    Some(confirmed) => Err(failed(confirmed)),
                    None => Err(self.over_budget(index, None, Some(&failure))),
                }
            }
            AbstractOutcome::Ran(operators, evaluations, _, None) => {
                Ok(ArmReport::new(tag, joint, evaluations, operators, None))
            }
            AbstractOutcome::Ran(operators, evaluations, product, Some(failure)) => {
                let confirmed = self.joint_within_budget(index, Some(product), Some(&failure))?;
                let total = evaluations.saturating_add(confirmed);
                Ok(ArmReport::new(tag, joint, total, operators, Some(*failure)))
            }
        }
    }

    /// The joint check of arm `index` if it fits the budget; otherwise the error with the
    /// abstracted check's evaluations `abstracted` and its failure `unconfirmed`.
    fn joint_within_budget(
        &self,
        index: usize,
        abstracted: Option<u128>,
        unconfirmed: Option<&ObligationFailure>,
    ) -> Result<u64, ObligationError> {
        let (_, plan) = self.arm(index)?;
        if self.joint_product(plan) > u128::from(self.settings.budget()) {
            return Err(self.over_budget(index, abstracted, unconfirmed));
        }
        self.joint(index)
    }

    /// The error of arm `index` past the budget.
    fn over_budget(
        &self,
        index: usize,
        abstracted: Option<u128>,
        unconfirmed: Option<&ObligationFailure>,
    ) -> ObligationError {
        let arm = self.arms.get(index).map_or("", |arm| arm.tag()).to_owned();
        let joint = self
            .plans
            .get(index)
            .map_or(0, |plan| self.joint_product(plan));
        ObligationError::OverBudget {
            arm,
            joint,
            abstracted,
            budget: self.settings.budget(),
            unconfirmed: unconfirmed.map(|failure| Box::new(failure.clone())),
        }
    }
}
