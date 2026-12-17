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
// Content:    sha256 73777b4a66025ea0a871858e31dea6d873e295b83db2c3a876be8dff3003f5e7

//! The source of `election`, as Cargo compiles it.

/// Each source file of `election`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 32] = [
    ("src/lib.rs", include_str!("../../../election/src/lib.rs")),
    (
        "src/constants.rs",
        include_str!("../../../election/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../election/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../election/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../election/src/types/set.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../election/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../election/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../election/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../election/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../election/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../election/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../election/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../election/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../election/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../election/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../election/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../election/src/types/event/event_from.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../election/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../election/src/step/mod.rs"),
    ),
    (
        "src/step/campaign.rs",
        include_str!("../../../election/src/step/campaign.rs"),
    ),
    (
        "src/step/ask.rs",
        include_str!("../../../election/src/step/ask.rs"),
    ),
    (
        "src/step/grant.rs",
        include_str!("../../../election/src/step/grant.rs"),
    ),
    (
        "src/step/win.rs",
        include_str!("../../../election/src/step/win.rs"),
    ),
    (
        "src/step/crash.rs",
        include_str!("../../../election/src/step/crash.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../election/src/operators.rs"),
    ),
    (
        "src/utils.rs",
        include_str!("../../../election/src/utils.rs"),
    ),
    (
        "src/cluster/mod.rs",
        include_str!("../../../election/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../election/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../election/src/cluster/action.rs"),
    ),
    (
        "src/cluster/election_cluster_actions.rs",
        include_str!("../../../election/src/cluster/election_cluster_actions.rs"),
    ),
    (
        "src/cluster/election_cluster_next.rs",
        include_str!("../../../election/src/cluster/election_cluster_next.rs"),
    ),
    (
        "src/cluster/election_cluster_claims.rs",
        include_str!("../../../election/src/cluster/election_cluster_claims.rs"),
    ),
];
