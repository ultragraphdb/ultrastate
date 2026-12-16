// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 98939407b24a789f79bffa35d1cecc0463984d6d0c2f4a3c73d7cce53349007d

//! Step agreement as the observer of an exploration.

use paxos_multi::{Action, ParliamentCluster};
use ultrastate_sweep::ExpansionObserver;

use crate::{ParliamentClusterModel, StepAgreement};

impl ExpansionObserver<ParliamentClusterModel> for StepAgreement {
    /// Checks each action's node, in `state`, taking its event.
    fn expanded(&self, _: &ParliamentClusterModel, state: &ParliamentCluster, actions: &[Action]) {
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
