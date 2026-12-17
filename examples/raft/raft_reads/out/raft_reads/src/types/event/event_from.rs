// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 3c65a43154c97b009074f85417b24e9f2eacda22664fcd951ca994c298e1867d

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::Raft { term, ready }) => {
                Event(EventCase::Raft { term, ready })
            }
            LocalEvent(LocalEventCase::Ask) => Event(EventCase::Ask),
            LocalEvent(LocalEventCase::Restart) => Event(EventCase::Restart),
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::Check {
                to,
                from,
                term,
                read,
            }) => Event(EventCase::Check {
                to,
                from,
                term,
                read,
            }),
            Message(MessageCase::Answer {
                to,
                from,
                term,
                read,
            }) => Event(EventCase::Answer {
                to,
                from,
                term,
                read,
            }),
        }
    }
}
