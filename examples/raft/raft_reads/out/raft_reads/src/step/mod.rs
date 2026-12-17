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
// Content:    sha256 884a9cd4322483548803f59d82ebca4a0556bf23b72ab182edcba5e348e7be43

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod answer;
mod ask;
mod check;
mod raft;
mod restart;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use answer::step_answer;
pub(crate) use ask::step_ask;
pub(crate) use check::step_check;
pub(crate) use raft::step_raft;
pub(crate) use restart::step_restart;

/// From `Step` (RaftReads.tla:64).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Raft {
            term: e_term,
            ready: e_ready,
        }) => step_raft(s, e_term, e_ready),
        Event(EventCase::Ask) => step_ask(s),
        Event(EventCase::Check {
            from: e_from,
            term: e_term,
            read: e_read,
            ..
        }) => step_check(s, e_from, e_term, e_read),
        Event(EventCase::Answer {
            from: e_from,
            term: e_term,
            read: e_read,
            ..
        }) => step_answer(s, e_from, e_term, e_read),
        Event(EventCase::Restart) => step_restart(s),
    }
}
