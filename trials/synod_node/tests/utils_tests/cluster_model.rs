// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The cluster of the committed crate, whose nodes meet only messages that were sent.

use paxos_single::{Action, SynodCluster};
use ultrastate_sweep::Model;

/// The cluster of `SynodCluster.tla`.
pub struct ClusterModel;

impl Model for ClusterModel {
    type State = SynodCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<SynodCluster> {
        vec![SynodCluster::init()]
    }

    fn actions(&self, state: &SynodCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(&self, state: &SynodCluster, action: Action) -> Option<SynodCluster> {
        state.next(action)
    }
}
