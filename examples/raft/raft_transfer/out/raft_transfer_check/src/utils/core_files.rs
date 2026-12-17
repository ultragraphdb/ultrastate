// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 0bfb6259b3a7f72005eab84e3e74e5b11f792ab940ab0cc5084047b464271421

//! The source of `raft_transfer`, as Cargo compiles it.

/// Each source file of `raft_transfer`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 35] = [
    (
        "src/lib.rs",
        include_str!("../../../raft_transfer/src/lib.rs"),
    ),
    (
        "src/constants.rs",
        include_str!("../../../raft_transfer/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../raft_transfer/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../raft_transfer/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../raft_transfer/src/types/set.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../raft_transfer/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../raft_transfer/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../raft_transfer/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../raft_transfer/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../raft_transfer/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../raft_transfer/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../raft_transfer/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../raft_transfer/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../raft_transfer/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../raft_transfer/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../raft_transfer/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../raft_transfer/src/types/event/event_from.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../raft_transfer/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../raft_transfer/src/step/mod.rs"),
    ),
    (
        "src/step/raft.rs",
        include_str!("../../../raft_transfer/src/step/raft.rs"),
    ),
    (
        "src/step/transfer.rs",
        include_str!("../../../raft_transfer/src/step/transfer.rs"),
    ),
    (
        "src/step/holds.rs",
        include_str!("../../../raft_transfer/src/step/holds.rs"),
    ),
    (
        "src/step/abort.rs",
        include_str!("../../../raft_transfer/src/step/abort.rs"),
    ),
    (
        "src/step/timeout_now.rs",
        include_str!("../../../raft_transfer/src/step/timeout_now.rs"),
    ),
    (
        "src/step/restart.rs",
        include_str!("../../../raft_transfer/src/step/restart.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../raft_transfer/src/operators.rs"),
    ),
    (
        "src/utils.rs",
        include_str!("../../../raft_transfer/src/utils.rs"),
    ),
    (
        "src/cluster/mod.rs",
        include_str!("../../../raft_transfer/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../raft_transfer/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/term_server_server_set.rs",
        include_str!("../../../raft_transfer/src/cluster/term_server_server_set.rs"),
    ),
    (
        "src/cluster/term_server_set.rs",
        include_str!("../../../raft_transfer/src/cluster/term_server_set.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../raft_transfer/src/cluster/action.rs"),
    ),
    (
        "src/cluster/raft_transfer_cluster_actions.rs",
        include_str!("../../../raft_transfer/src/cluster/raft_transfer_cluster_actions.rs"),
    ),
    (
        "src/cluster/raft_transfer_cluster_next.rs",
        include_str!("../../../raft_transfer/src/cluster/raft_transfer_cluster_next.rs"),
    ),
    (
        "src/cluster/raft_transfer_cluster_claims.rs",
        include_str!("../../../raft_transfer/src/cluster/raft_transfer_cluster_claims.rs"),
    ),
];
