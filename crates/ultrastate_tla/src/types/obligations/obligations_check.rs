// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Obligations;
use crate::utils::abstract_outcome::AbstractOutcome;
use crate::{ArmReport, ObligationError, ObligationFailure, ObligationReport};

impl Obligations<'_> {
    /// Checks every arm's obligations, in `Step`'s order, and stops at the first that fails.
    ///
    /// # Errors
    /// - [`ObligationError::Failed`] with the arm or operator, the state and the event of the
    ///   first failure;
    /// - [`ObligationError::OverBudget`] when an arm fits neither the joint nor the abstracted
    ///   check within the budget, with the abstracted failure the joint check could not confirm.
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

    /// The obligations of arm `index`: jointly when the joint check is within the abstraction
    /// limit or the arm calls no operator to abstract; abstracted otherwise, with a failure of
    /// the abstraction confirmed jointly.
    fn check_at(&self, index: usize) -> Result<ArmReport, ObligationError> {
        let tag = self.arms.get(index).map_or("", |arm| arm.tag());
        let joint = self.joint_product(index);
        let has_calls = self
            .arms
            .get(index)
            .is_some_and(|arm| !arm.operators().is_empty());
        if joint <= u128::from(self.settings.abstraction_limit()) || !has_calls {
            let evaluations = self.joint_within_budget(index, None, None)?;
            return Ok(ArmReport::new(tag, joint, evaluations, Vec::new(), None));
        }
        match self.abstracted(index)? {
            AbstractOutcome::OverBudget(product) => {
                let evaluations = self.joint_within_budget(index, Some(product), None)?;
                Ok(ArmReport::new(tag, joint, evaluations, Vec::new(), None))
            }
            AbstractOutcome::Ran {
                operators,
                evaluations,
                failure: None,
                ..
            } => Ok(ArmReport::new(tag, joint, evaluations, operators, None)),
            AbstractOutcome::Ran {
                operators,
                evaluations,
                product,
                failure: Some(failure),
            } => {
                let confirmed = self.joint_within_budget(index, Some(product), Some(&failure))?;
                let total = evaluations.saturating_add(confirmed);
                Ok(ArmReport::new(tag, joint, total, operators, Some(failure)))
            }
        }
    }

    /// The joint check of arm `index` if it fits the budget, with the abstracted check's
    /// evaluations `abstracted` and its failure `unconfirmed` for the error when it does not.
    fn joint_within_budget(
        &self,
        index: usize,
        abstracted: Option<u128>,
        unconfirmed: Option<&ObligationFailure>,
    ) -> Result<u64, ObligationError> {
        let joint = self.joint_product(index);
        if joint > u128::from(self.settings.budget()) {
            return Err(ObligationError::OverBudget {
                arm: self.arms.get(index).map_or("", |arm| arm.tag()).to_owned(),
                joint,
                abstracted,
                budget: self.settings.budget(),
                unconfirmed: unconfirmed.map(|failure| Box::new(failure.clone())),
            });
        }
        self.joint(index)
    }
}
