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
