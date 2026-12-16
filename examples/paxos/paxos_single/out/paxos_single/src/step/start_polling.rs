// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 fa600ce395175e6770412d17d3fa76813a7f087f2fc7d5ea790493e96e000f29

//! The arm of `step` for the event `StartPolling`.

use crate::{
    is_majority, max_vote_dec, narrow, quiet, senders, Int, Node, NodeOut, Set, Status, NO_DECREE,
};

/// From the arm `e.tag = "StartPolling"` of `Step` (SynodPriest.tla:126).
pub(crate) fn step_start_polling(s: Node, e_q: Set, e_d: Int) -> NodeOut {
    let max_vote_dec_value = max_vote_dec(s);
    if (s.status == Status::Trying) && is_majority(e_q) && (e_q & !senders(s) == 0) {
        quiet({
            let mut r = s;
            r.status = Status::Polling;
            r.quorum = e_q;
            r.voters = 0;
            r.decree = narrow(if max_vote_dec_value == NO_DECREE {
                i32::from(e_d)
            } else {
                max_vote_dec_value
            });
            r
        })
    } else {
        quiet(s)
    }
}
