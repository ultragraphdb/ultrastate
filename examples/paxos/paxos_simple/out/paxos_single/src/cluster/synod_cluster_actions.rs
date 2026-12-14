// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 7eeb26ca1cc781bfd0f271a356e6081ce5ec727c0eb2eeb557921375a75001cc

//! The actions of `SynodCluster`.

use crate::{Action, Event, Message, SynodCluster, LOCAL_EVENT, PRIEST};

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
            Message::NextBallot { to, .. }
            | Message::LastVote { to, .. }
            | Message::BeginBallot { to, .. }
            | Message::Voted { to, .. }
            | Message::Success { to, .. } => i32::from(to),
        }
    }
}
