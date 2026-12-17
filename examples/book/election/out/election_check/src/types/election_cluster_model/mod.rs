// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 20bff3885d0b5432f743ebe204308d991da96870793f455a5648556c1b2b7d23

//! The type `ElectionClusterModel`.

use election::{Action, ElectionCluster};
use ultrastate_sweep::{Model, Property};

/// The cluster of `ElectionCluster.tla` as an `ultrastate_sweep` model: `ElectionCluster::init`,
/// the actions of a state and `next`, with the invariants the core translates as properties:
/// `OneLeader`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ElectionClusterModel;

impl ElectionClusterModel {
    /// The file name of the model's configuration.
    pub const CONFIG: &'static str = "MCElectionCluster.cfg";

    /// The variables of `ElectionCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 2] = ["nodes", "net"];
}

impl Model for ElectionClusterModel {
    type State = ElectionCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<ElectionCluster> {
        vec![ElectionCluster::init()]
    }

    fn actions(&self, state: &ElectionCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(&self, last_state: &ElectionCluster, action: Action) -> Option<ElectionCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::always("OneLeader", |_, s: &ElectionCluster| {
            s.one_leader()
        })]
    }
}
