// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 a59d4d3fa6e6cb5a959afcaa9010cd48fcf268e740d04323a453671dbb018a45

//! The actions of `RaftSessionsCluster`.

use crate::{Action, Event, Message, MessageCase, RaftSessionsCluster, CLIENT, LOCAL_EVENT};

impl RaftSessionsCluster {
    /// The actions of `Next` (RaftSessionsCluster.tla:66) in this state, in order: each node of
    /// `Server` with each event of `LocalEvent`, then each message of `net` delivered to its
    /// addressee, `to`.
    pub fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let net = self.net;
        CLIENT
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
            Message(MessageCase::Snapshot { to, .. }) => i32::from(to),
        }
    }
}
