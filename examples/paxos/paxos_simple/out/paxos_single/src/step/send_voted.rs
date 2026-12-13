// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 7083f1e6282f3431bb15df57a2bfae7faecd3b518ed1b14f009ecdfb1b5297ae

//! The arm of `step` for the event `SendVoted`.

use crate::{narrow, owner, quiet, send, Message, Node, NodeOut, NO_BALLOT};

/// From the arm `e.tag = "SendVoted"` of `Step` (SynodPriest.tla:145).
pub(crate) fn step_send_voted(s: Node) -> NodeOut {
    if i32::from(s.prev_bal) != NO_BALLOT {
        send(
            s,
            Message::Voted {
                to: narrow(owner(i32::from(s.prev_bal))),
                b: s.prev_bal,
                pst: s.me,
            },
        )
    } else {
        quiet(s)
    }
}
