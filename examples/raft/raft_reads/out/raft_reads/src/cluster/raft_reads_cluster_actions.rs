// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 369f801e1f16dd8285402ad04dab952ef34ff240a8fa6e2fb711de9d9414535b

//! The actions of `RaftReadsCluster`.

use crate::{Action, Event, Message, MessageCase, RaftReadsCluster, LOCAL_EVENT, SERVER};

impl RaftReadsCluster {
    /// The actions of `Next` (RaftReadsCluster.tla:56) in this state, in order: each node of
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
            Message(MessageCase::Check { to, .. }) | Message(MessageCase::Answer { to, .. }) => {
                i32::from(to)
            }
        }
    }
}
