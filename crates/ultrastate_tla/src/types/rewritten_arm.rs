// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::arm_evaluator::ArmEvaluator;

/// An arm with its abstracted calls replaced by slots, and each call with the positions of the
/// fields of `Node` it reads and its operator's name.
pub(crate) struct RewrittenArm {
    pub arm: ArmEvaluator,
    pub calls: Vec<(ArmEvaluator, Vec<usize>, String)>,
}
