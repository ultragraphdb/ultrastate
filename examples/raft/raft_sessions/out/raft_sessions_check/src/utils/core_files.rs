// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 b2d27335457158d9e95d2a250ea507a56673bd0bd8041e439c595016c6934f12

//! The source of `raft_sessions`, as Cargo compiles it.

/// Each source file of `raft_sessions`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 33] = [
    (
        "src/lib.rs",
        include_str!("../../../raft_sessions/src/lib.rs"),
    ),
    (
        "src/constants.rs",
        include_str!("../../../raft_sessions/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../raft_sessions/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../raft_sessions/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../raft_sessions/src/types/set.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../raft_sessions/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../raft_sessions/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../raft_sessions/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../raft_sessions/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../raft_sessions/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../raft_sessions/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../raft_sessions/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../raft_sessions/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../raft_sessions/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../raft_sessions/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../raft_sessions/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../raft_sessions/src/types/event/event_from.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../raft_sessions/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../raft_sessions/src/step/mod.rs"),
    ),
    (
        "src/step/apply.rs",
        include_str!("../../../raft_sessions/src/step/apply.rs"),
    ),
    (
        "src/step/ship.rs",
        include_str!("../../../raft_sessions/src/step/ship.rs"),
    ),
    (
        "src/step/snapshot.rs",
        include_str!("../../../raft_sessions/src/step/snapshot.rs"),
    ),
    (
        "src/step/restart.rs",
        include_str!("../../../raft_sessions/src/step/restart.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../raft_sessions/src/operators.rs"),
    ),
    (
        "src/utils.rs",
        include_str!("../../../raft_sessions/src/utils.rs"),
    ),
    (
        "src/cluster/mod.rs",
        include_str!("../../../raft_sessions/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../raft_sessions/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/command.rs",
        include_str!("../../../raft_sessions/src/cluster/command.rs"),
    ),
    (
        "src/cluster/command_seq2.rs",
        include_str!("../../../raft_sessions/src/cluster/command_seq2.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../raft_sessions/src/cluster/action.rs"),
    ),
    (
        "src/cluster/raft_sessions_cluster_actions.rs",
        include_str!("../../../raft_sessions/src/cluster/raft_sessions_cluster_actions.rs"),
    ),
    (
        "src/cluster/raft_sessions_cluster_next.rs",
        include_str!("../../../raft_sessions/src/cluster/raft_sessions_cluster_next.rs"),
    ),
    (
        "src/cluster/raft_sessions_cluster_claims.rs",
        include_str!("../../../raft_sessions/src/cluster/raft_sessions_cluster_claims.rs"),
    ),
];
