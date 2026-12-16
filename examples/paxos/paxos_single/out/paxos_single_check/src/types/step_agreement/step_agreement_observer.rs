// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 dd7893dfe9e19a261212c337183b8ce617c8bfe1317afc36320473cd185fdd9f

//! Step agreement as the observer of an exploration.

use paxos_single::{Action, SynodCluster};
use ultrastate_sweep::ExpansionObserver;

use crate::{StepAgreement, SynodClusterModel};

impl ExpansionObserver<SynodClusterModel> for StepAgreement {
    /// Checks each action's node, in `state`, taking its event.
    fn expanded(&self, _: &SynodClusterModel, state: &SynodCluster, actions: &[Action]) {
        for action in actions {
            let node = usize::try_from(action.node())
                .ok()
                .and_then(|i| state.nodes().get(i));
            match node {
                Some(node) => self.check(*node, action.event()),
                None => self.fail(format!(
                    "an action of the node {}, not in the cluster",
                    action.node()
                )),
            }
        }
    }
}
