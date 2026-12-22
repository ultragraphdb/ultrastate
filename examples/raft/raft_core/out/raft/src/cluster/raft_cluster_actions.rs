// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 286ad602b4fb0ee81fd9c2bd367b1b0c24794960f2326ac9496a88473219fd4c

//! The actions of `RaftCluster`.

use crate::{Action, Event, Message, MessageCase, RaftCluster, LOCAL_EVENT, SERVER};

impl RaftCluster {
    /// The actions of `Next` (RaftCluster.tla:91) in this state, in order: each node of `Server`
    /// with each event of `LocalEvent`, then each message of `net` delivered to its addressee,
    /// `to`.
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
            Message(MessageCase::RequestVote { to, .. })
            | Message(MessageCase::RequestVoteResponse { to, .. })
            | Message(MessageCase::AppendEntries { to, .. })
            | Message(MessageCase::AppendEntriesResponse { to, .. }) => i32::from(to),
        }
    }
}
