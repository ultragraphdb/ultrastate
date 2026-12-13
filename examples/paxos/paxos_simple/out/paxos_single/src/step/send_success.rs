// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 07:42:48 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 0f8e3cba64fe, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen2 --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 4644d120fd9aee608bfa5449bc37b92425e2c91963510b59e569f25e5d447d87

//! The arm of `step` for the event `SendSuccess`.

use crate::{quiet, send, Int, Message, Node, NodeOut, NO_DECREE};

/// From the arm `e.tag = "SendSuccess"` of `Step` (SynodPriest.tla:159).
pub(crate) fn step_send_success(s: Node, e_to: Int) -> NodeOut {
    if i32::from(s.outcome) != NO_DECREE {
        send(
            s,
            Message::Success {
                to: e_to,
                d: s.outcome,
            },
        )
    } else {
        quiet(s)
    }
}
