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
// Content:    sha256 8573033f293aa6f310eeee13c8afc2326a0cbb08aa662c41f923bd844423d40e

//! Every value of `Message` (RaftServer.tla:45), and α checked over them.

use raft::Message;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 1224 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 1224, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    request_vote_values(&mut all);
    request_vote_response_values(&mut all);
    append_entries_values(&mut all);
    append_entries_response_values(&mut all);
    all
}

/// The values of `Message` tagged `RequestVote`.
fn request_vote_values(all: &mut Vec<Message>) {
    for x0 in -2..=4 {
        for x1 in -2..=4 {
            for x2 in -2..=4 {
                for x3 in -2..=4 {
                    for x4 in -2..=4 {
                        all.extend(Message::request_vote(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Message` tagged `RequestVoteResponse`.
fn request_vote_response_values(all: &mut Vec<Message>) {
    for x0 in -2..=4 {
        for x1 in -2..=4 {
            for x2 in -2..=4 {
                for x3 in [false, true] {
                    all.extend(Message::request_vote_response(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Message` tagged `AppendEntries`.
fn append_entries_values(all: &mut Vec<Message>) {
    for x0 in -2..=4 {
        for x1 in -2..=4 {
            for x2 in -2..=4 {
                for x3 in -2..=4 {
                    for x4 in -2..=4 {
                        for x5 in super::entry_seq1::values() {
                            for x6 in -2..=4 {
                                all.extend(Message::append_entries(x0, x1, x2, x3, x4, x5, x6));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The values of `Message` tagged `AppendEntriesResponse`.
fn append_entries_response_values(all: &mut Vec<Message>) {
    for x0 in -2..=4 {
        for x1 in -2..=4 {
            for x2 in -2..=4 {
                for x3 in [false, true] {
                    for x4 in -2..=4 {
                        all.extend(Message::append_entries_response(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}
