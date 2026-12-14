// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 11:22:07 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 607914a273f0, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 c0ac98de8dc54c181179020d836c7982bb8c0b134e1d9be11f1e47b06f0732fb

//! Successor sets as the observer of an exploration.

use paxos_single::{Action, SynodCluster};
use ultrastate_sweep::ExpansionObserver;

use crate::{SuccessorSets, SynodClusterModel};

impl ExpansionObserver<SynodClusterModel> for SuccessorSets {
    /// Compares the successors of `state` by `actions`.
    fn expanded(&self, _: &SynodClusterModel, state: &SynodCluster, actions: &[Action]) {
        self.check(state, actions);
    }
}
