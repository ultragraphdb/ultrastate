// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The generated cluster as a model whose states cover others.

use raft::{Action, IndexTermValueSet, Node, RaftCluster, TermIndexTermValueSet, TermServerSet};
use raft_check::RaftClusterModel;
use ultrastate_sweep::{Covering, Model, Property};

/// The generated cluster of `RaftCluster.tla`, where a state covers those that differ from it only
/// in having fewer messages in the network.
///
/// The conditions of [`Covering`], for a state `b` that covers `a` and a step of server `p` with
/// the event `e` that leads from `a` to `a'`:
///
/// - **Order.** It is the inclusion of the networks.
/// - **Step.** `e` is a local event or a message in the network of `a`, so `b` offers it too, and
///   `Step` gives both the same node and the same messages. No history is computed from the
///   network. So if `b` takes the step, the state it reaches covers `a'`. If it does not, the step
///   changes neither the node nor the network of `b`. Then `a'` has the histories of `a`: `p`
///   became no leader and applied nothing, and if it leads, the step in which it was elected or
///   last extended its log recorded that log in `leaderLog`. So `b` covers `a'`.
/// - **Preserved.** `ElectionSafety`, `LogMatching` and `StateMachineSafety` do not read the
///   network. `LeaderCompleteness` requires something of each committed entry, and more messages
///   commit no fewer entries. `AppliedCommitted` requires that an entry is committed, which more
///   messages can bring about, so it is not preserved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RaftCovering;

impl Model for RaftCovering {
    type State = RaftCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftCluster> {
        RaftClusterModel::default().init_states()
    }

    fn actions(&self, state: &RaftCluster, actions: &mut Vec<Action>) {
        RaftClusterModel::default().actions(state, actions);
    }

    fn next_state(&self, last_state: &RaftCluster, action: Action) -> Option<RaftCluster> {
        RaftClusterModel::default().next_state(last_state, action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("ElectionSafety", |_, s: &RaftCluster| s.election_safety()),
            Property::always("LogMatching", |_, s: &RaftCluster| s.log_matching()),
            Property::always("LeaderCompleteness", |_, s: &RaftCluster| {
                s.leader_completeness()
            }),
            Property::always("AppliedCommitted", |_, s: &RaftCluster| {
                s.applied_committed()
            }),
            Property::always("StateMachineSafety", |_, s: &RaftCluster| {
                s.state_machine_safety()
            }),
        ]
    }
}

impl Covering for RaftCovering {
    /// Every variable but the network.
    type Control = (
        [Node; 3],
        TermServerSet,
        TermIndexTermValueSet,
        IndexTermValueSet,
    );

    fn control(&self, state: &RaftCluster) -> Self::Control {
        (
            *state.nodes(),
            state.elected(),
            state.leader_log(),
            state.applied(),
        )
    }

    fn covers(&self, covering: &RaftCluster, covered: &RaftCluster) -> bool {
        let (more, fewer) = (covering.net(), covered.net());
        fewer.len() <= more.len() && fewer.iter().all(|message| more.contains(message))
    }

    /// The number of messages in the network.
    fn rank(&self, state: &RaftCluster) -> usize {
        state.net().len()
    }

    fn preserved(&self) -> Vec<&'static str> {
        vec![
            "ElectionSafety",
            "LogMatching",
            "LeaderCompleteness",
            "StateMachineSafety",
        ]
    }
}
