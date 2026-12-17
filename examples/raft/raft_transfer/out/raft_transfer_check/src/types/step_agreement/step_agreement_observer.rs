// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 d0e63369b7ea5fce99e8f43328aa4d03091f684a5e8fefd41d6daa4f2c8a6160

//! Step agreement as the observer of an exploration.

use raft_transfer::{Action, RaftTransferCluster};
use ultrastate_sweep::ExpansionObserver;

use crate::{RaftTransferClusterModel, StepAgreement};

impl ExpansionObserver<RaftTransferClusterModel> for StepAgreement {
    /// Checks each action's node, in `state`, taking its event.
    fn expanded(
        &self,
        _: &RaftTransferClusterModel,
        state: &RaftTransferCluster,
        actions: &[Action],
    ) {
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
