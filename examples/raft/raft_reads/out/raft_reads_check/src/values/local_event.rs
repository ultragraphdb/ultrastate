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
// Content:    sha256 7958b2229dfefae2c3bf5d30a2e5319d00c4b38d4ed3ef51260f5e3046f3257f

//! Every value of `LocalEvent` (RaftReads.tla:46), and α checked over them.

use raft_reads::LocalEvent;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `LocalEvent`, whose TLA+ set has 6 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("LocalEvent", Some("LocalEvent")), 6, &values());
}

/// Every value of `LocalEvent`, variant by variant in declaration order.
pub(super) fn values() -> Vec<LocalEvent> {
    let mut all = Vec::new();
    raft_values(&mut all);
    ask_values(&mut all);
    restart_values(&mut all);
    all
}

/// The values of `LocalEvent` tagged `Raft`.
fn raft_values(all: &mut Vec<LocalEvent>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            all.extend(LocalEvent::raft(x0, x1));
        }
    }
}

/// The values of `LocalEvent` tagged `Ask`.
fn ask_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::ask());
}

/// The values of `LocalEvent` tagged `Restart`.
fn restart_values(all: &mut Vec<LocalEvent>) {
    all.push(LocalEvent::restart());
}
