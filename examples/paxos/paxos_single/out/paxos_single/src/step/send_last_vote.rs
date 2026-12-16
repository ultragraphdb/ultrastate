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
// Content:    sha256 785818ad0858df077f0ff51c101dab8f1ae416e099e6b92a88949ab6dea11c68

//! The arm of `step` for the event `SendLastVote`.

use crate::{narrow, owner, quiet, send, Message, MessageCase, Node, NodeOut};

/// From the arm `e.tag = "SendLastVote"` of `Step` (SynodPriest.tla:115).
pub(crate) fn step_send_last_vote(s: Node) -> NodeOut {
    if s.next_bal > s.prev_bal {
        send(
            s,
            Message(MessageCase::LastVote {
                to: narrow(owner(i32::from(s.next_bal))),
                b: s.next_bal,
                pst: s.me,
                vbal: s.prev_bal,
                vdec: s.prev_dec,
            }),
        )
    } else {
        quiet(s)
    }
}
