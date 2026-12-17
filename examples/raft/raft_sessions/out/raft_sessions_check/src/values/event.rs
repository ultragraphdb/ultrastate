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
// Content:    sha256 a959b0eab83c208e82deec9a82d400ba9e8f0e1e67ea65e2efc37c6e0a05c3b9

//! Every value of `Event` (RaftSessions.tla:49), and α checked over them.

use raft_sessions::Event;
use ultrastate_tla::Oracle;

use super::combine::arrays;
use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 29 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 29, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    apply_values(&mut all);
    ship_values(&mut all);
    restart_values(&mut all);
    snapshot_values(&mut all);
    all
}

/// The values of `Event` tagged `Apply`.
fn apply_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            all.extend(Event::apply(x0, x1));
        }
    }
}

/// The values of `Event` tagged `Ship`.
fn ship_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        all.extend(Event::ship(x0));
    }
}

/// The values of `Event` tagged `Restart`.
fn restart_values(all: &mut Vec<Event>) {
    all.push(Event::restart());
}

/// The values of `Event` tagged `Snapshot`.
fn snapshot_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in arrays::<_, 2>(0..=1) {
                all.extend(Event::snapshot(x0, x1, x2));
            }
        }
    }
}
