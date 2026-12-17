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
// Content:    sha256 73d0d2de396f0742047c3f16547dcdf5143412603afe34fc481886e1b570da72

//! The actions of `RaftTransferCluster`.

use crate::{Action, Event, Message, MessageCase, RaftTransferCluster, LOCAL_EVENT, SERVER};

impl RaftTransferCluster {
    /// The actions of `Next` (RaftTransferCluster.tla:52) in this state, in order: each node of
    /// `Server` with each event of `LocalEvent`, then each message of `net` delivered to its
    /// addressee, `to`.
    pub fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let net = self.net;
        SERVER
            .into_iter()
            .flat_map(|p| LOCAL_EVENT.into_iter().map(move |e| Action::new(p, e)))
            .chain(
                net.iter()
                    .map(|m| Action::new(Self::addressee(m), Event::from(m))),
            )
    }

    /// The node `m` is addressed to: its field `to`.
    fn addressee(m: Message) -> i32 {
        match m {
            Message(MessageCase::TimeoutNow { to, .. }) => i32::from(to),
        }
    }
}
