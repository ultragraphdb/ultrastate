// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checks of a scripted step against the specification, through `tla-rs`.

use paxos_single::{step, Event, Node, SynodCluster};
use paxos_single_check::{Alpha, AlphaState};
use ultrastate_tla::{Value, ValueKey};

use crate::{ScriptError, ScriptedRun};

impl ScriptedRun {
    /// `Ok` when the generated `step` and `Step` agree through α on `node` taking `event`, on the
    /// next state and the outbox, compared by `tla-rs`'s equality.
    pub(super) fn check_step(&self, node: Node, event: Event) -> Result<(), ScriptError> {
        let oracle = &self.oracle;
        let spec = oracle.step(&node.alpha(oracle)?, &event.alpha(oracle)?)?;
        let generated = step(node, event).alpha(oracle)?;
        if ValueKey::new(generated.clone())? == ValueKey::new(spec.clone())? {
            return Ok(());
        }
        Err(ScriptError::StepDisagrees {
            node: node.me(),
            event,
            generated: generated.to_string(),
            spec: spec.to_string(),
        })
    }

    /// `Ok` when `next`, through α, is one of `tla-rs`'s successors of the current state under
    /// `Next`, compared by `tla-rs`'s equality.
    pub(super) fn check_successor(
        &self,
        node: i32,
        event: Event,
        next: &SynodCluster,
    ) -> Result<(), ScriptError> {
        let oracle = &self.oracle;
        let reached = next.alpha_state(oracle)?;
        let compared = oracle.compare_successors(
            &self.state.alpha_state(oracle)?,
            std::slice::from_ref(&reached),
        )?;
        if compared.only_generated().is_empty() {
            return Ok(());
        }
        Err(ScriptError::NotASuccessor {
            node,
            event,
            state: show(&reached),
        })
    }
}

/// A state as `<<v1, v2, ...>>`, one value per variable.
fn show(state: &[Value]) -> String {
    let values: Vec<String> = state.iter().map(ToString::to_string).collect();
    format!("<<{}>>", values.join(", "))
}

#[cfg(test)]
#[path = "../../../tests/types/scripted_run/scripted_run_check_tests.rs"]
mod scripted_run_check_tests;
