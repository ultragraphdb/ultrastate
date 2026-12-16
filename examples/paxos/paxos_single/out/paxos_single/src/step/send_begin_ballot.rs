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
// Content:    sha256 43778b8cc547da39ab1a833215b597a7dbcd17d9ce343cdb3a47bedca99a65f2

//! The arm of `step` for the event `SendBeginBallot`.

use crate::{
    bit_in, quiet, send, Int, Message, MessageCase, Node, NodeOut, Status, NO_BALLOT, NO_DECREE,
};

/// From the arm `e.tag = "SendBeginBallot"` of `Step` (SynodPriest.tla:135).
pub(crate) fn step_send_begin_ballot(s: Node, e_to: Int) -> NodeOut {
    if ((s.status == Status::Polling) && bit_in(i32::from(e_to), s.quorum))
        && ((i32::from(s.last_tried) != NO_BALLOT) && (i32::from(s.decree) != NO_DECREE))
    {
        send(
            s,
            Message(MessageCase::BeginBallot {
                to: e_to,
                b: s.last_tried,
                d: s.decree,
            }),
        )
    } else {
        quiet(s)
    }
}
