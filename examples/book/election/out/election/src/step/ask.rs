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
// Content:    sha256 a017ce8b6e8ed512a61cfc3b4b763de6d375b143a7c002c804a68ad9f4bc8fd2

//! The arm of `step` for the event `Ask`.

use crate::{quiet, send, Int, Message, MessageCase, Node, NodeOut, NO_VOTE};

/// From the arm `e.tag = "Ask"` of `Step` (ElectionNode.tla:47).
pub(crate) fn step_ask(s: Node, e_from: Int) -> NodeOut {
    if (i32::from(s.vote) == NO_VOTE) || (s.vote == e_from) {
        send(
            {
                let mut r = s;
                r.vote = e_from;
                r
            },
            Message(MessageCase::Grant {
                to: e_from,
                from: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
