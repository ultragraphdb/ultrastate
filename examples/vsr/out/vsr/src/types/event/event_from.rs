// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 18e48930a1fdda5ce9f477450c43e547438cd70a21bcb56a900fd37cc6b8fd87

//! The conversions into `Event`.

use crate::{Event, EventCase, LocalEvent, LocalEventCase, Message, MessageCase};

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent(LocalEventCase::ClientRequest { op }) => {
                Event(EventCase::ClientRequest { op })
            }
            LocalEvent(LocalEventCase::Timeout) => Event(EventCase::Timeout),
            LocalEvent(LocalEventCase::SendCommit) => Event(EventCase::SendCommit),
            LocalEvent(LocalEventCase::SendDoViewChange) => Event(EventCase::SendDoViewChange),
            LocalEvent(LocalEventCase::Crash) => Event(EventCase::Crash),
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message(MessageCase::Prepare { to, v, op, n, k }) => {
                Event(EventCase::Prepare { to, v, op, n, k })
            }
            Message(MessageCase::PrepareOk { to, v, n, i }) => {
                Event(EventCase::PrepareOk { to, v, n, i })
            }
            Message(MessageCase::Commit { to, v, k }) => Event(EventCase::Commit { to, v, k }),
            Message(MessageCase::StartViewChange { to, v, i }) => {
                Event(EventCase::StartViewChange { to, v, i })
            }
            Message(MessageCase::DoViewChange { to, v, l, vn, k, i }) => {
                Event(EventCase::DoViewChange { to, v, l, vn, k, i })
            }
            Message(MessageCase::StartView { to, v, l, k }) => {
                Event(EventCase::StartView { to, v, l, k })
            }
            Message(MessageCase::Recovery { to, i, x }) => Event(EventCase::Recovery { to, i, x }),
            Message(MessageCase::RecoveryResponse { to, v, x, l, k, j }) => {
                Event(EventCase::RecoveryResponse { to, v, x, l, k, j })
            }
        }
    }
}
