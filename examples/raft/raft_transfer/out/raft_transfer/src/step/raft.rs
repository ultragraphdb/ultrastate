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
// Content:    sha256 08c148de13127661b6cc3a5f9d50e74220275242991089d5fa8184d04aef449f

//! The arm of `step` for the event `Raft`.

use crate::{narrow, quiet, Int, Node, NodeOut, NIL};

/// From the arm `e.tag = "Raft"` of `Step` (RaftTransfer.tla:56).
pub(crate) fn step_raft(s: Node, e_term: Int, e_leads: bool) -> NodeOut {
    if (e_term == s.term) && (e_leads == s.leads) {
        quiet(s)
    } else {
        quiet({
            let mut r = s;
            r.term = e_term;
            r.leads = e_leads;
            r.stand = false;
            r.target = narrow(NIL);
            r
        })
    }
}
