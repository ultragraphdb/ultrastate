// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 e816a2f90557b98b750cbfbe5cd2d82ce00555008cb13cf353c90de348cf66b3

//! The actions of `RaftCluster`.

use crate::{Action, Event, Message, MessageCase, RaftCluster, LOCAL_EVENT, SERVER};

impl RaftCluster {
    /// The actions of `Next` (RaftCluster.tla:66) in this state, in order: each node of `Server`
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
