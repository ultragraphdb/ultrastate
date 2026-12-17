// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 f9265dc318eaeb17826b1cfbc4b8e8fb91aee9a5f8ac98bb7299c1d931e575e9

//! `step`: a node's next state and outgoing message for one event, one module per event.

mod apply;
mod restart;
mod ship;
mod snapshot;
use crate::{Event, EventCase, Node, NodeOut};
pub(crate) use apply::step_apply;
pub(crate) use restart::step_restart;
pub(crate) use ship::step_ship;
pub(crate) use snapshot::step_snapshot;

/// From `Step` (RaftSessions.tla:56).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Apply {
            client: e_client,
            serial: e_serial,
        }) => step_apply(s, e_client, e_serial),
        Event(EventCase::Ship { to: e_to }) => step_ship(s, e_to),
        Event(EventCase::Snapshot {
            at: e_at,
            last: e_last,
            ..
        }) => step_snapshot(s, e_at, e_last),
        Event(EventCase::Restart) => step_restart(s),
    }
}
