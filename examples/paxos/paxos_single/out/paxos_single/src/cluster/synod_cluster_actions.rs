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
// Content:    sha256 37c829d0f03c344fb8522a9bf158d765a4ac6236192085e5b58c0727108fe23d

//! The actions of `SynodCluster`.

use crate::{Action, Event, Message, MessageCase, SynodCluster, LOCAL_EVENT, PRIEST};

impl SynodCluster {
    /// The actions of `Next` (SynodCluster.tla:42) in this state, in order: each node of `Priest`
    /// with each event of `LocalEvent`, then each message of `net` delivered to its addressee,
    /// `to`.
    pub fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let net = self.net;
        PRIEST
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
            Message(MessageCase::NextBallot { to, .. })
            | Message(MessageCase::LastVote { to, .. })
            | Message(MessageCase::BeginBallot { to, .. })
            | Message(MessageCase::Voted { to, .. })
            | Message(MessageCase::Success { to, .. }) => i32::from(to),
        }
    }
}
