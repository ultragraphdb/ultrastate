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
// Content:    sha256 55913bb65dd858ab41aed42bd1f7de7b97ec542cfd96676e1e9521b4b77518fd

//! Every value of `Message` (RaftTransfer.tla:43), and α checked over them.

use raft_transfer::Message;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 6 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 6, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    timeout_now_values(&mut all);
    all
}

/// The values of `Message` tagged `TimeoutNow`.
fn timeout_now_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Message::timeout_now(x0, x1));
        }
    }
}
