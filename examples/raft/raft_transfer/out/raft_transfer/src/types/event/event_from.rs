// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 4feae39a49698d50bc9f4cf8d10073f7ec77233f483e945ed38fe1ae33ef4265

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::Raft { term, leads }) => {
                Event(EventCase::Raft { term, leads })
            }
            LocalEvent(LocalEventCase::Transfer { server }) => {
                Event(EventCase::Transfer { server })
            }
            LocalEvent(LocalEventCase::Holds { server }) => Event(EventCase::Holds { server }),
            LocalEvent(LocalEventCase::Abort) => Event(EventCase::Abort),
            LocalEvent(LocalEventCase::Restart) => Event(EventCase::Restart),
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::TimeoutNow { to, term }) => {
                Event(EventCase::TimeoutNow { to, term })
            }
        }
    }
}
