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
// Content:    sha256 26f684087456e7c47c3e40b3c9a7f2535f19a3f8f24da2e62caaba56c93b1c2f

//! Every value of `Message` (RaftReads.tla:43), and α checked over them.

use raft_reads::Message;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 72 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 72, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    check_values(&mut all);
    answer_values(&mut all);
    all
}

/// The values of `Message` tagged `Check`.
fn check_values(all: &mut Vec<Message>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in -1..=3 {
                for x3 in -1..=3 {
                    all.extend(Message::check(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Message` tagged `Answer`.
fn answer_values(all: &mut Vec<Message>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in -1..=3 {
                for x3 in -1..=3 {
                    all.extend(Message::answer(x0, x1, x2, x3));
                }
            }
        }
    }
}
