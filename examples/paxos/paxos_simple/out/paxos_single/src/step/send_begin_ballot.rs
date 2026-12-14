// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 10441ebba5158914c676896bcd053e75a4ac8e99940ec1c4761560e8e0b61fcc

//! The arm of `step` for the event `SendBeginBallot`.

use crate::{bit_in, quiet, send, Int, Message, Node, NodeOut, Status, NO_BALLOT, NO_DECREE};

/// From the arm `e.tag = "SendBeginBallot"` of `Step` (SynodPriest.tla:135).
pub(crate) fn step_send_begin_ballot(s: Node, e_to: Int) -> NodeOut {
    if ((s.status == Status::Polling) && bit_in(i32::from(e_to), s.quorum))
        && ((i32::from(s.last_tried) != NO_BALLOT) && (i32::from(s.decree) != NO_DECREE))
    {
        send(
            s,
            Message::BeginBallot {
                to: e_to,
                b: s.last_tried,
                d: s.decree,
            },
        )
    } else {
        quiet(s)
    }
}
