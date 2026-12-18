// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `ScriptedRun`.

mod scripted_run_check;

use std::path::Path;

use paxos_single::{Event, LocalEvent, Message, MessageCase, SynodCluster};
use ultrastate_tla::{Oracle, SpecPaths, TlaModel};

use crate::ScriptError;

/// A scripted run of the generated Synod cluster: events applied one at a time from
/// `SynodCluster::init`, each as the action of `actions` that names it, through `next`. Each
/// step is checked through α against the specification: the node's step against `Step`, and
/// the next state against `tla-rs`'s successors under `Next`.
pub struct ScriptedRun {
    oracle: Oracle,
    state: SynodCluster,
    steps: usize,
}

impl ScriptedRun {
    /// The file name of the model configuration of the committed crates.
    pub const CONFIG: &'static str = "MCSynodCluster.cfg";

    /// A run at the initial state, checked against the model of [`Self::CONFIG`].
    ///
    /// # Errors
    /// The errors of [`Self::with_config`].
    pub fn new() -> Result<Self, ScriptError> {
        Self::with_config(Self::CONFIG)
    }

    /// A run at the initial state, checked against the model the configuration named `config`
    /// sets, in the folder of the models the example's `config.path` names.
    ///
    /// # Errors
    /// [`ScriptError::Load`] when that file cannot be used or the model does not load, and [`ScriptError::Oracle`] when the
    /// oracle cannot be built on it.
    pub fn with_config(config: &str) -> Result<Self, ScriptError> {
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let model = SpecPaths::read(&example)?.config().join(config);
        Ok(Self {
            oracle: Oracle::new(&TlaModel::load(&model)?)?,
            state: SynodCluster::init(),
            steps: 0,
        })
    }

    /// The state the steps so far reached.
    #[must_use]
    pub fn state(&self) -> &SynodCluster {
        &self.state
    }

    /// The steps applied, each checked against the specification.
    #[must_use]
    pub fn steps(&self) -> usize {
        self.steps
    }

    /// Priest `node` takes the local event `event`, checked against the specification.
    ///
    /// # Errors
    /// - [`ScriptError::NotAnAction`] when no action of the state is `node` taking `event`;
    /// - [`ScriptError::StepDisagrees`] when `step` and `Step` disagree on it;
    /// - [`ScriptError::Unchanged`] when both agree, and `next` has no next state for it;
    /// - [`ScriptError::NotASuccessor`] when the next state is none of `Next`'s successors;
    /// - [`ScriptError::Oracle`] when the oracle cannot evaluate `Step` or `Next`.
    pub fn take(&mut self, node: i32, event: LocalEvent) -> Result<(), ScriptError> {
        self.apply(node, Event::from(event))
    }

    /// `message`, taken from `net`, is delivered to its addressee, `to`, checked against the
    /// specification.
    ///
    /// # Errors
    /// The errors of [`Self::take`], for the addressee taking `message`.
    pub fn deliver(&mut self, message: Message) -> Result<(), ScriptError> {
        self.apply(addressee(message), Event::from(message))
    }

    /// Node `node` takes `event`, checked against the specification: the action's node,
    /// `nodes[node]`, is checked against `Step` first, then `next` takes the step, and its next
    /// state is checked against `Next`. A step the code leaves unchanged and `Step` does not
    /// therefore fails as a disagreement.
    ///
    /// # Errors
    /// - [`ScriptError::NotAnAction`] when no action of the state is `node` taking `event`;
    /// - [`ScriptError::StepDisagrees`] when `step` and `Step` disagree on it;
    /// - [`ScriptError::Unchanged`] when both agree, and `next` has no next state for it;
    /// - [`ScriptError::NotASuccessor`] when the next state is none of `Next`'s successors;
    /// - [`ScriptError::Oracle`] when the oracle cannot evaluate `Step` or `Next`.
    fn apply(&mut self, node: i32, event: Event) -> Result<(), ScriptError> {
        let nodes = self.state.nodes();
        let (current, action) = (self.state.actions())
            .find(|a| a.node() == node && a.event() == event)
            .and_then(|a| Some((*nodes.get(usize::try_from(a.node()).ok()?)?, a)))
            .ok_or(ScriptError::NotAnAction { node, event })?;
        self.check_step(current, event)?;
        let next = (self.state.next(action)).ok_or(ScriptError::Unchanged { node, event })?;
        self.check_successor(node, event, &next)?;
        self.state = next;
        self.steps += 1;
        Ok(())
    }
}

/// The node `message` is addressed to: its field `to`.
fn addressee(message: Message) -> i32 {
    match message.case() {
        MessageCase::NextBallot { to, .. }
        | MessageCase::LastVote { to, .. }
        | MessageCase::BeginBallot { to, .. }
        | MessageCase::Voted { to, .. }
        | MessageCase::Success { to, .. } => i32::from(to),
    }
}
