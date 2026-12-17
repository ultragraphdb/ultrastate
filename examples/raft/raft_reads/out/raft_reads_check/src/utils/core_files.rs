// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 2268fad27c69216aeba05bfe032c1a88f698aa5a87775c917d8d051a8510e1cc

//! The source of `raft_reads`, as Cargo compiles it.

/// Each source file of `raft_reads`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 35] = [
    ("src/lib.rs", include_str!("../../../raft_reads/src/lib.rs")),
    (
        "src/constants.rs",
        include_str!("../../../raft_reads/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../raft_reads/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../raft_reads/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../raft_reads/src/types/set.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../raft_reads/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../raft_reads/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../raft_reads/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../raft_reads/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../raft_reads/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../raft_reads/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../raft_reads/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../raft_reads/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../raft_reads/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../raft_reads/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../raft_reads/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../raft_reads/src/types/event/event_from.rs"),
    ),
    (
        "src/types/message_seq2/mod.rs",
        include_str!("../../../raft_reads/src/types/message_seq2/mod.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../raft_reads/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../raft_reads/src/step/mod.rs"),
    ),
    (
        "src/step/raft.rs",
        include_str!("../../../raft_reads/src/step/raft.rs"),
    ),
    (
        "src/step/ask.rs",
        include_str!("../../../raft_reads/src/step/ask.rs"),
    ),
    (
        "src/step/check.rs",
        include_str!("../../../raft_reads/src/step/check.rs"),
    ),
    (
        "src/step/answer.rs",
        include_str!("../../../raft_reads/src/step/answer.rs"),
    ),
    (
        "src/step/restart.rs",
        include_str!("../../../raft_reads/src/step/restart.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../raft_reads/src/operators.rs"),
    ),
    (
        "src/utils.rs",
        include_str!("../../../raft_reads/src/utils.rs"),
    ),
    (
        "src/cluster/mod.rs",
        include_str!("../../../raft_reads/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../raft_reads/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/server_term_read_set.rs",
        include_str!("../../../raft_reads/src/cluster/server_term_read_set.rs"),
    ),
    (
        "src/cluster/server_term_read_server_set.rs",
        include_str!("../../../raft_reads/src/cluster/server_term_read_server_set.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../raft_reads/src/cluster/action.rs"),
    ),
    (
        "src/cluster/raft_reads_cluster_actions.rs",
        include_str!("../../../raft_reads/src/cluster/raft_reads_cluster_actions.rs"),
    ),
    (
        "src/cluster/raft_reads_cluster_next.rs",
        include_str!("../../../raft_reads/src/cluster/raft_reads_cluster_next.rs"),
    ),
    (
        "src/cluster/raft_reads_cluster_claims.rs",
        include_str!("../../../raft_reads/src/cluster/raft_reads_cluster_claims.rs"),
    ),
];
