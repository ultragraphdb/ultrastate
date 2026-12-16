// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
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
