// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_eval::{Evaluator, Value};

use super::ModelCheck;
use crate::TlaModel;
use crate::types::observed_successors::ObservedSuccessors;
use crate::types::step_memo::StepMemo;
use crate::utils::call_through_constant::call_through_constant;

impl ModelCheck {
    /// The check [`ModelCheck::run`] makes, with each state the search expands shown to
    /// `observer` with its successors under the next-state relation, in `tla-rs`'s order,
    /// repeats included, before the search receives them. `observer` runs on the search's
    /// threads.
    ///
    /// A search that finds no violation, deadlock or error expands each distinct state once,
    /// and shows a state after the one it was first reached from; `tla-rs` searches again, with
    /// one worker, after a failure, and then shows states again.
    ///
    /// `Step` is computed once for each distinct pair of arguments in the successors, when
    /// [`Oracle::new`](crate::Oracle::new) would accept it: `Step` reads its arguments alone,
    /// so the successors are those of [`ModelCheck::run`]. The invariants and properties
    /// evaluate it as written.
    #[must_use]
    pub fn run_observed<O>(model: &TlaModel, workers: usize, observer: O) -> Self
    where
        O: Fn(&Arc<[Value]>, &[Arc<[Value]>]) + Sync,
    {
        let memo = StepMemo::new(model).ok().map(Arc::new);
        let mut shared = false;
        let mut checked = Self::searched(model, workers, |evaluator| {
            let once = (memo.as_ref()).and_then(|memo| stepping_once(model, evaluator, memo));
            shared = once.is_some();
            ObservedSuccessors::new(once.unwrap_or_else(|| evaluator.clone()), observer)
        });
        checked.steps_computed = (memo.filter(|_| shared)).map(|memo| memo.computed());
        checked
    }

    /// The distinct pairs of arguments [`ModelCheck::run_observed`] computed `Step` on; `None`
    /// when it did not share them, and after [`ModelCheck::run`].
    #[must_use]
    pub fn steps_computed(&self) -> Option<usize> {
        self.steps_computed
    }
}

/// `evaluator`, over `model`'s specification with the search's definitions added, taking each
/// `Step` from `memo`; `None` when nothing calls `Step`.
fn stepping_once(
    model: &TlaModel,
    evaluator: &Evaluator,
    memo: &Arc<StepMemo>,
) -> Option<Evaluator> {
    let step = model.module().definition("Step")?;
    let spec = call_through_constant(evaluator.spec(), step)?;
    Some(model.evaluator_with(Arc::new(spec), memo.function()))
}
