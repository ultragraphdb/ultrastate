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
// Content:    sha256 a3d9a1873ddcb0da8d5c412f0fa043024f53838645f1829df50331a338c5afe8

//! The arm of `step` for the event `TimeoutNow`.

use crate::{quiet, Int, Node, NodeOut};

/// From the arm `e.tag = "TimeoutNow"` of `Step` (RaftTransfer.tla:69).
pub(crate) fn step_timeout_now(s: Node, e_term: Int) -> NodeOut {
    if (e_term == s.term) && (!s.leads) {
        quiet({
            let mut r = s;
            r.stand = true;
            r
        })
    } else {
        quiet(s)
    }
}
