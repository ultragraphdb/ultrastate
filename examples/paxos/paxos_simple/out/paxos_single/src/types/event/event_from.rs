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
// Content:    sha256 a98fcafd7aef81621069463f427cd9e40dd2503cb40290671144fbe6aa3d1153

//! The conversions into `Event`.

use crate::{Event, LocalEvent, Message};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent::TryNewBallot { b } => Event::TryNewBallot { b },
            LocalEvent::SendNextBallot { to } => Event::SendNextBallot { to },
            LocalEvent::SendBeginBallot { to } => Event::SendBeginBallot { to },
            LocalEvent::SendSuccess { to } => Event::SendSuccess { to },
            LocalEvent::StartPolling { q, d } => Event::StartPolling { q, d },
            LocalEvent::SendLastVote => Event::SendLastVote,
            LocalEvent::SendVoted => Event::SendVoted,
            LocalEvent::Succeed => Event::Succeed,
            LocalEvent::Forget => Event::Forget,
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message::NextBallot { to, b } => Event::NextBallot { to, b },
            Message::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => Event::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            },
            Message::BeginBallot { to, b, d } => Event::BeginBallot { to, b, d },
            Message::Voted { to, b, pst } => Event::Voted { to, b, pst },
            Message::Success { to, d } => Event::Success { to, d },
        }
    }
}
