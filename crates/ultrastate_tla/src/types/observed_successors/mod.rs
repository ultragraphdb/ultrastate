// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use tla_tools_checker::search::Successors;
use tla_tools_eval::{Evaluator, Result, Value};
use tla_tools_resolve::DefId;

/// A state, one value per variable.
type State = Arc<[Value]>;

/// The states `evaluator` gives `tla-rs`'s search, each state's successors shown to `observer`,
/// repeats included, before the search receives the first of them. A state whose successors do
/// not evaluate is not shown: the search reports the error.
pub(crate) struct ObservedSuccessors<O> {
    evaluator: Evaluator,
    observer: O,
}

impl<O> ObservedSuccessors<O>
where
    O: Fn(&State, &[State]),
{
    /// The successors `evaluator` gives, shown to `observer`.
    pub(crate) fn new(evaluator: Evaluator, observer: O) -> Self {
        Self {
            evaluator,
            observer,
        }
    }
}

impl<O> Successors for ObservedSuccessors<O>
where
    O: Fn(&State, &[State]),
{
    fn init_states(
        &self,
        init: &[DefId],
        found: &mut dyn FnMut(State) -> Result<bool>,
    ) -> Result<()> {
        self.evaluator.init_states(init, found)
    }

    fn next_states(
        &self,
        next: DefId,
        state: &State,
        found: &mut dyn FnMut(State) -> Result<bool>,
    ) -> Result<()> {
        let mut successors = Vec::new();
        self.evaluator.next_states(next, state, &mut |successor| {
            successors.push(successor);
            Ok(true)
        })?;
        (self.observer)(state, &successors);
        for successor in successors {
            if !found(successor)? {
                break;
            }
        }
        Ok(())
    }
}
