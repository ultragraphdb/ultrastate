// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 ff9495d34c3b3731105485738148b4bf8578923412529d9e1b6b31df3aa35639

//! The type `VsrClusterModel`.

use ultrastate_sweep::{Model, Property};
use vsr::{Action, VsrCluster};

/// The cluster of `VsrCluster.tla` as an `ultrastate_sweep` model: `VsrCluster::init`, the actions
/// of a state and `next`, with the invariants the core translates as properties: `CommitInLog`,
/// `CommittedAgree`, `CommittedKept`, `CommittedSurvives`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct VsrClusterModel;

impl VsrClusterModel {
    /// The model's configuration, as a path from this crate's folder.
    pub const CONFIG: &'static str = "../../spec/MCVsrCluster.cfg";

    /// The variables of `VsrCluster.tla`, in the order it declares them.
    pub const VARIABLES: [&'static str; 3] = ["nodes", "net", "committed"];
}

impl Model for VsrClusterModel {
    type State = VsrCluster;
    type Action = Action;

    fn init_states(&self) -> Vec<VsrCluster> {
        vec![VsrCluster::init()]
    }

    fn actions(&self, state: &VsrCluster, actions: &mut Vec<Action>) {
        actions.extend(state.actions());
    }

    fn next_state(&self, last_state: &VsrCluster, action: Action) -> Option<VsrCluster> {
        last_state.next(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("CommitInLog", |_, s: &VsrCluster| s.commit_in_log()),
            Property::always("CommittedAgree", |_, s: &VsrCluster| s.committed_agree()),
            Property::always("CommittedKept", |_, s: &VsrCluster| s.committed_kept()),
            Property::always("CommittedSurvives", |_, s: &VsrCluster| {
                s.committed_survives()
            }),
        ]
    }
}
