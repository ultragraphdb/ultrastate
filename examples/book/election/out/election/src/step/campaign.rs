// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 867e3634e4cee6f2df30383c1d4eab42b1b5836caad062d45a0b0e0ca1a1499f

//! The arm of `step` for the event `Campaign`.

use crate::{bit, quiet, send, Int, Message, MessageCase, Node, NodeOut, NO_VOTE};

/// From the arm `e.tag = "Campaign"` of `Step` (ElectionNode.tla:42).
pub(crate) fn step_campaign(s: Node, e_to: Int) -> NodeOut {
    if (i32::from(s.vote) == NO_VOTE) || (s.vote == s.me) {
        send(
            {
                let mut r = s;
                r.vote = s.me;
                let old = r.backers;
                r.backers = old | bit(i32::from(s.me));
                r
            },
            Message(MessageCase::Ask {
                to: e_to,
                from: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
