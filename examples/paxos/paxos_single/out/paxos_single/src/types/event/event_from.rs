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
// Content:    sha256 8ae1ba2434f19ff42a197afff9ddbcd4be4ec20125072e346eee26f6e0f55b10

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::TryNewBallot { b }) => Event(EventCase::TryNewBallot { b }),
            LocalEvent(LocalEventCase::SendNextBallot { to }) => {
                Event(EventCase::SendNextBallot { to })
            }
            LocalEvent(LocalEventCase::SendBeginBallot { to }) => {
                Event(EventCase::SendBeginBallot { to })
            }
            LocalEvent(LocalEventCase::SendSuccess { to }) => Event(EventCase::SendSuccess { to }),
            LocalEvent(LocalEventCase::StartPolling { q, d }) => {
                Event(EventCase::StartPolling { q, d })
            }
            LocalEvent(LocalEventCase::SendLastVote) => Event(EventCase::SendLastVote),
            LocalEvent(LocalEventCase::SendVoted) => Event(EventCase::SendVoted),
            LocalEvent(LocalEventCase::Succeed) => Event(EventCase::Succeed),
            LocalEvent(LocalEventCase::Forget) => Event(EventCase::Forget),
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::NextBallot { to, b }) => Event(EventCase::NextBallot { to, b }),
            Message(MessageCase::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            }) => Event(EventCase::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            }),
            Message(MessageCase::BeginBallot { to, b, d }) => {
                Event(EventCase::BeginBallot { to, b, d })
            }
            Message(MessageCase::Voted { to, b, pst }) => Event(EventCase::Voted { to, b, pst }),
            Message(MessageCase::Success { to, d }) => Event(EventCase::Success { to, d }),
        }
    }
}
