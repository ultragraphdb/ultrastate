// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 69d5071a2afdda50bf24a9be45395126ef2d6033422467182e1709533558ba8b

//! The source of `raft`, as Cargo compiles it.

/// Each source file of `raft`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 43] = [
    ("src/lib.rs", include_str!("../../../raft/src/lib.rs")),
    (
        "src/constants.rs",
        include_str!("../../../raft/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../raft/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../raft/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../raft/src/types/set.rs"),
    ),
    (
        "src/types/entry/mod.rs",
        include_str!("../../../raft/src/types/entry/mod.rs"),
    ),
    (
        "src/types/entry_seq2/mod.rs",
        include_str!("../../../raft/src/types/entry_seq2/mod.rs"),
    ),
    (
        "src/types/role.rs",
        include_str!("../../../raft/src/types/role.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../raft/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../raft/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../raft/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../raft/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/entry_seq1/mod.rs",
        include_str!("../../../raft/src/types/entry_seq1/mod.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../raft/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../raft/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../raft/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../raft/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../raft/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../raft/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../raft/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../raft/src/types/event/event_from.rs"),
    ),
    (
        "src/types/message_seq2/mod.rs",
        include_str!("../../../raft/src/types/message_seq2/mod.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../raft/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../raft/src/step/mod.rs"),
    ),
    (
        "src/step/timeout.rs",
        include_str!("../../../raft/src/step/timeout.rs"),
    ),
    (
        "src/step/request_vote.rs",
        include_str!("../../../raft/src/step/request_vote.rs"),
    ),
    (
        "src/step/request_vote_response.rs",
        include_str!("../../../raft/src/step/request_vote_response.rs"),
    ),
    (
        "src/step/client_request.rs",
        include_str!("../../../raft/src/step/client_request.rs"),
    ),
    (
        "src/step/append_entries.rs",
        include_str!("../../../raft/src/step/append_entries.rs"),
    ),
    (
        "src/step/append_entries_response.rs",
        include_str!("../../../raft/src/step/append_entries_response.rs"),
    ),
    (
        "src/step/restart.rs",
        include_str!("../../../raft/src/step/restart.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../raft/src/operators.rs"),
    ),
    ("src/utils.rs", include_str!("../../../raft/src/utils.rs")),
    (
        "src/cluster/mod.rs",
        include_str!("../../../raft/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../raft/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/term_server_set.rs",
        include_str!("../../../raft/src/cluster/term_server_set.rs"),
    ),
    (
        "src/cluster/term_index_term_value_set.rs",
        include_str!("../../../raft/src/cluster/term_index_term_value_set.rs"),
    ),
    (
        "src/cluster/index_term_term_value_set.rs",
        include_str!("../../../raft/src/cluster/index_term_term_value_set.rs"),
    ),
    (
        "src/cluster/index_term_value_set.rs",
        include_str!("../../../raft/src/cluster/index_term_value_set.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../raft/src/cluster/action.rs"),
    ),
    (
        "src/cluster/raft_cluster_actions.rs",
        include_str!("../../../raft/src/cluster/raft_cluster_actions.rs"),
    ),
    (
        "src/cluster/raft_cluster_next.rs",
        include_str!("../../../raft/src/cluster/raft_cluster_next.rs"),
    ),
    (
        "src/cluster/raft_cluster_claims.rs",
        include_str!("../../../raft/src/cluster/raft_cluster_claims.rs"),
    ),
];
