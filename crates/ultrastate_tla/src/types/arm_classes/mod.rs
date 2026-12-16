// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_eval::Value;

use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::representatives::Representatives;
use crate::{ClassOutcome, Obligations};

/// An abstracted arm of `Step` on every value of the fields it reads
/// ([`Obligations::classes`]): the nodes fall into classes on which its calls take the same
/// values, so that `tla-rs` evaluates each call on every node and the arm once a class.
pub struct ArmClasses<'o, 'm> {
    pub(crate) obligations: &'o Obligations<'m>,
    pub(crate) calls: Vec<ArmEvaluator>,
    pub(crate) representatives: Representatives,
    /// The number of each class.
    pub(crate) classes: HashMap<Vec<String>, usize>,
    /// The number of values of the fields read only outside the calls.
    pub(crate) free: usize,
    pub(crate) events: Vec<Value>,
    pub(crate) outcomes: Vec<ClassOutcome>,
}

impl ArmClasses<'_, '_> {
    /// The events of the arm's tag.
    #[must_use]
    pub fn events(&self) -> &[Value] {
        &self.events
    }

    /// The arm's outcomes, the event varying fastest. [`ArmClasses::visit`] names a run of them
    /// by the position of its first.
    #[must_use]
    pub fn outcomes(&self) -> &[ClassOutcome] {
        &self.outcomes
    }
}
