// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a comparison sees: a kept state missing, one that is not reachable, and a control that
//! leaves a history out.

use raft::{Action, Node, RaftCluster, TermIndexTermValueSet, TermServerSet};
use raft_cover::{Comparison, RaftCovering};
use ultrastate_sweep::{Covering, CoveringSearch, Model, Property};

/// [`RaftCovering`] with a control that leaves out `applied`, which a restart, unlike the
/// `commitIndex` it follows, does not reset.
struct Forgetful;

impl Model for Forgetful {
    type State = RaftCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<RaftCluster> {
        RaftCovering::default().init_states()
    }

    fn actions(&self, state: &RaftCluster, actions: &mut Vec<Action>) {
        RaftCovering::default().actions(state, actions);
    }

    fn next_state(&self, last_state: &RaftCluster, action: Action) -> Option<RaftCluster> {
        RaftCovering::default().next_state(last_state, action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        Vec::new()
    }
}

impl Covering for Forgetful {
    type Control = ([Node; 3], TermServerSet, TermIndexTermValueSet);

    fn control(&self, state: &RaftCluster) -> Self::Control {
        (*state.nodes(), state.elected(), state.leader_log())
    }

    fn covers(&self, covering: &RaftCluster, covered: &RaftCluster) -> bool {
        RaftCovering::default().covers(covering, covered)
    }

    fn preserved(&self) -> Vec<&'static str> {
        Vec::new()
    }
}

#[test]
fn a_control_without_a_history_leaves_states_uncovered() {
    let report = CoveringSearch::new(Forgetful).run().unwrap();
    let comparison = Comparison::of(RaftCovering::default(), report.kept(), 4).unwrap();
    assert!(comparison.not_covered() > 0, "{comparison}");
    assert_eq!(comparison.not_reachable(), 0);
    assert!(!comparison.agrees());
}

#[test]
fn a_state_that_is_missing_or_not_reachable_is_counted() {
    let mut kept = CoveringSearch::new(RaftCovering::default())
        .run()
        .unwrap()
        .kept()
        .to_vec();
    let last = kept.pop().unwrap();
    let comparison = Comparison::of(RaftCovering::default(), &kept, 4).unwrap();
    assert!(comparison.not_covered() >= 1);
    // A state counted twice stands for one that the exploration does not reach.
    kept.extend([last, last]);
    let twice = Comparison::of(RaftCovering::default(), &kept, 4).unwrap();
    assert_eq!((twice.not_covered(), twice.not_reachable()), (0, 1));
    assert!(!twice.agrees());
    let text = "reachable: 403101\nreachable and not covered: 0\nkept and not reachable: 1";
    assert_eq!(twice.to_string(), text);
}
