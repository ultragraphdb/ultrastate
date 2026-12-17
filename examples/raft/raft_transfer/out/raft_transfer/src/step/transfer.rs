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
// Content:    sha256 14ae947e8dc35bbffe231e8d4b0172eebfba9388e8a7a19f0dc81a729eba5ece

//! The arm of `step` for the event `Transfer`.

use crate::{quiet, Int, Node, NodeOut, NIL};

/// From the arm `e.tag = "Transfer"` of `Step` (RaftTransfer.tla:60).
pub(crate) fn step_transfer(s: Node, e_server: Int) -> NodeOut {
    if s.leads && (i32::from(s.target) == NIL) && (e_server != s.me) {
        quiet({
            let mut r = s;
            r.target = e_server;
            r
        })
    } else {
        quiet(s)
    }
}
