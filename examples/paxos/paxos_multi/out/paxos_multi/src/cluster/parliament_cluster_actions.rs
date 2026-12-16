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
// Content:    sha256 4c7ce79c750343b430972e057537070ff46e83acec680bad736189411a7adf17

//! The actions of `ParliamentCluster`.

use crate::{Action, Event, Message, MessageCase, ParliamentCluster, LEGISLATOR, LOCAL_EVENT};

impl ParliamentCluster {
    /// The actions of `Next` (ParliamentCluster.tla:58) in this state, in order: each node of
    /// `Legislator` with each event of `LocalEvent`, then each message of `net` delivered to its
    /// addressee, `to`.
    pub fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let net = self.net;
        LEGISLATOR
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
