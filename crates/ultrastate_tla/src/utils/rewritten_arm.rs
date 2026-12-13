// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::arm_evaluator::ArmEvaluator;

/// An arm with its abstracted calls replaced by slots, and an evaluator per replaced call, in
/// slot order: feeding the calls' values to the slots must give the arm's own result.
pub(crate) struct RewrittenArm {
    pub arm: ArmEvaluator,
    pub calls: Vec<ArmEvaluator>,
}
