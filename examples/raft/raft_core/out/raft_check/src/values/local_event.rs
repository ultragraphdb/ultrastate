// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 9e487bcb0cff65b87093482acb0f1d51da96126b6f8720735e4a4109fdabc9d9

//! Every value of `LocalEvent` (RaftServer.tla:56), and α checked over them.

use raft::LocalEvent;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 3 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 3, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    timeout_values(&mut all);
    restart_values(&mut all);
    client_request_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `Timeout`.
fn timeout_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::timeout());
}

/// The values of `LocalEvent` tagged `Restart`.
fn restart_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::restart());
}

/// The values of `LocalEvent` tagged `ClientRequest`.
fn client_request_values(all: &mut Vec<LocalEvent>) {
    for x0 in -2..=4 {
        all.extend(LocalEvent::client_request(x0));
    }
}
