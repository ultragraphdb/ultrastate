// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 8ef38dfdee9f2ec4b0a9a14673e2b190fdd646ee6b1858d71c551ba7a740e821

//! The arm of `step` for the event `RequestVote`.

use crate::{quiet, send, up_to_date, update_term, Int, Message, MessageCase, Node, NodeOut, NIL};

/// From the arm `e.tag = "RequestVote"` of `Step` (RaftServer.tla:172).
pub(crate) fn step_request_vote(
    s: Node,
    e_term: Int,
    e_candidate_id: Int,
    e_last_log_index: Int,
    e_last_log_term: Int,
) -> NodeOut {
    let u = update_term(s, i32::from(e_term));
    if (e_term == u.current_term)
        && ((i32::from(u.voted_for) == NIL) || (u.voted_for == e_candidate_id))
        && up_to_date(
            i32::from(e_last_log_term),
            i32::from(e_last_log_index),
            u.log,
        )
    {
        send(
            {
                let mut r = u;
                r.voted_for = e_candidate_id;
                r
            },
            Message(MessageCase::RequestVoteResponse {
                to: e_candidate_id,
                from: s.me,
                term: u.current_term,
                vote_granted: true,
            }),
        )
    } else {
        if e_term < u.current_term {
            send(
                u,
                Message(MessageCase::RequestVoteResponse {
                    to: e_candidate_id,
                    from: s.me,
                    term: u.current_term,
                    vote_granted: false,
                }),
            )
        } else {
            quiet(u)
        }
    }
}
