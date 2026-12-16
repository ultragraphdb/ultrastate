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
// Content:    sha256 1b9d5953fe89dd5feb618c480ba9d5714b2615494366b7d63c92e7515229d9e5

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::TryNewBallot { b }) => Event(EventCase::TryNewBallot { b }),
            LocalEvent(LocalEventCase::Propose { num, d }) => Event(EventCase::Propose { num, d }),
            LocalEvent(LocalEventCase::Forget) => Event(EventCase::Forget),
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::NextBallot { to, b, n }) => {
                Event(EventCase::NextBallot { to, b, n })
            }
            Message(MessageCase::LastVote {
                to,
                b,
                pst,
                vote,
                known,
            }) => Event(EventCase::LastVote {
                to,
                b,
                pst,
                vote,
                known,
            }),
            Message(MessageCase::BeginBallot { to, b, q, num, d }) => {
                Event(EventCase::BeginBallot { to, b, q, num, d })
            }
            Message(MessageCase::Voted { to, b, num, pst }) => {
                Event(EventCase::Voted { to, b, num, pst })
            }
            Message(MessageCase::Success { to, num, d }) => {
                Event(EventCase::Success { to, num, d })
            }
        }
    }
}
