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
// Content:    sha256 cc65ece8a4a655a0ee027e82056854963d428a00fb0d10500e45550409ae5010

//! The arm of `step` for the event `SendVoted`.

use crate::{narrow, owner, quiet, send, Message, MessageCase, Node, NodeOut, NO_BALLOT};

/// From the arm `e.tag = "SendVoted"` of `Step` (SynodPriest.tla:145).
pub(crate) fn step_send_voted(s: Node) -> NodeOut {
    if i32::from(s.prev_bal) != NO_BALLOT {
        send(
            s,
            Message(MessageCase::Voted {
                to: narrow(owner(i32::from(s.prev_bal))),
                b: s.prev_bal,
                pst: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
