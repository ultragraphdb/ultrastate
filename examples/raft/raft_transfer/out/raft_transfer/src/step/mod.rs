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
// Content:    sha256 c32daef8b8ded26714f12d5ed585c9cfded88e314cf2277866c0fd2f6c7c72e0

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod abort;
mod holds;
mod raft;
mod restart;
mod timeout_now;
mod transfer;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use abort::step_abort;
pub(crate) use holds::step_holds;
pub(crate) use raft::step_raft;
pub(crate) use restart::step_restart;
pub(crate) use timeout_now::step_timeout_now;
pub(crate) use transfer::step_transfer;

/// From `Step` (RaftTransfer.tla:55).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Raft {
            term: e_term,
            leads: e_leads,
        }) => step_raft(s, e_term, e_leads),
        Event(EventCase::Transfer { server: e_server }) => step_transfer(s, e_server),
        Event(EventCase::Holds { server: e_server }) => step_holds(s, e_server),
        Event(EventCase::Abort) => step_abort(s),
        Event(EventCase::TimeoutNow { term: e_term, .. }) => step_timeout_now(s, e_term),
        Event(EventCase::Restart) => step_restart(s),
    }
}
