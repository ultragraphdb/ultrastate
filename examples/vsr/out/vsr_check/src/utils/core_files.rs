// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:24 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/config/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 97172993e30c26b8f636f356ecd52bfaf8477dc1c42483d7c7d1304c6c9e0dcc

//! The source of `vsr`, as Cargo compiles it.

/// Each source file of `vsr`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 45] = [
    ("src/lib.rs", include_str!("../../../vsr/src/lib.rs")),
    (
        "src/constants.rs",
        include_str!("../../../vsr/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../vsr/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../vsr/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../vsr/src/types/set.rs"),
    ),
    (
        "src/types/status.rs",
        include_str!("../../../vsr/src/types/status.rs"),
    ),
    (
        "src/types/int_seq1/mod.rs",
        include_str!("../../../vsr/src/types/int_seq1/mod.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../vsr/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../vsr/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../vsr/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../vsr/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../vsr/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../vsr/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../vsr/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../vsr/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../vsr/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../vsr/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../vsr/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../vsr/src/types/event/event_from.rs"),
    ),
    (
        "src/types/message_seq2/mod.rs",
        include_str!("../../../vsr/src/types/message_seq2/mod.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../vsr/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../vsr/src/step/mod.rs"),
    ),
    (
        "src/step/client_request.rs",
        include_str!("../../../vsr/src/step/client_request.rs"),
    ),
    (
        "src/step/prepare.rs",
        include_str!("../../../vsr/src/step/prepare.rs"),
    ),
    (
        "src/step/prepare_ok.rs",
        include_str!("../../../vsr/src/step/prepare_ok.rs"),
    ),
    (
        "src/step/send_commit.rs",
        include_str!("../../../vsr/src/step/send_commit.rs"),
    ),
    (
        "src/step/commit.rs",
        include_str!("../../../vsr/src/step/commit.rs"),
    ),
    (
        "src/step/timeout.rs",
        include_str!("../../../vsr/src/step/timeout.rs"),
    ),
    (
        "src/step/start_view_change.rs",
        include_str!("../../../vsr/src/step/start_view_change.rs"),
    ),
    (
        "src/step/send_do_view_change.rs",
        include_str!("../../../vsr/src/step/send_do_view_change.rs"),
    ),
    (
        "src/step/do_view_change.rs",
        include_str!("../../../vsr/src/step/do_view_change.rs"),
    ),
    (
        "src/step/start_view.rs",
        include_str!("../../../vsr/src/step/start_view.rs"),
    ),
    (
        "src/step/crash.rs",
        include_str!("../../../vsr/src/step/crash.rs"),
    ),
    (
        "src/step/recovery.rs",
        include_str!("../../../vsr/src/step/recovery.rs"),
    ),
    (
        "src/step/recovery_response.rs",
        include_str!("../../../vsr/src/step/recovery_response.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../vsr/src/operators.rs"),
    ),
    ("src/utils.rs", include_str!("../../../vsr/src/utils.rs")),
    (
        "src/cluster/mod.rs",
        include_str!("../../../vsr/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../vsr/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/commitment.rs",
        include_str!("../../../vsr/src/cluster/commitment.rs"),
    ),
    (
        "src/cluster/commitment_seq1.rs",
        include_str!("../../../vsr/src/cluster/commitment_seq1.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../vsr/src/cluster/action.rs"),
    ),
    (
        "src/cluster/vsr_cluster_actions.rs",
        include_str!("../../../vsr/src/cluster/vsr_cluster_actions.rs"),
    ),
    (
        "src/cluster/vsr_cluster_next.rs",
        include_str!("../../../vsr/src/cluster/vsr_cluster_next.rs"),
    ),
    (
        "src/cluster/vsr_cluster_claims.rs",
        include_str!("../../../vsr/src/cluster/vsr_cluster_claims.rs"),
    ),
];
