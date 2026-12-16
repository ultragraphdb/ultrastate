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
// Content:    sha256 77f2aa463d9205b0a816fcb1b86e4569a0b28a40cef23598cdacf35f757cfb41

//! The actions of `ParliamentCluster`.

use crate::{Action, Event, Message, MessageCase, ParliamentCluster, LEGISLATOR, LOCAL_EVENT};

impl ParliamentCluster {
    /// The actions of `Next` (ParliamentCluster.tla:55) in this state, in order: each node of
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
