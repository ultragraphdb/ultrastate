// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:22 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 d547b32626683f85c96470e450d864be878594b1c9f2f8aef22cca4463dd9cba

//! The source of `paxos_multi`, as Cargo compiles it.

/// Each source file of `paxos_multi`: its path and its text.
pub(crate) const CORE_FILES: [(&str, &str); 39] = [
    (
        "src/lib.rs",
        include_str!("../../../paxos_multi/src/lib.rs"),
    ),
    (
        "src/constants.rs",
        include_str!("../../../paxos_multi/src/constants.rs"),
    ),
    (
        "src/types/mod.rs",
        include_str!("../../../paxos_multi/src/types/mod.rs"),
    ),
    (
        "src/types/int.rs",
        include_str!("../../../paxos_multi/src/types/int.rs"),
    ),
    (
        "src/types/set.rs",
        include_str!("../../../paxos_multi/src/types/set.rs"),
    ),
    (
        "src/types/status.rs",
        include_str!("../../../paxos_multi/src/types/status.rs"),
    ),
    (
        "src/types/vote/mod.rs",
        include_str!("../../../paxos_multi/src/types/vote/mod.rs"),
    ),
    (
        "src/types/node/mod.rs",
        include_str!("../../../paxos_multi/src/types/node/mod.rs"),
    ),
    (
        "src/types/local_event/mod.rs",
        include_str!("../../../paxos_multi/src/types/local_event/mod.rs"),
    ),
    (
        "src/types/local_event/local_event_case.rs",
        include_str!("../../../paxos_multi/src/types/local_event/local_event_case.rs"),
    ),
    (
        "src/types/local_event/local_event_debug.rs",
        include_str!("../../../paxos_multi/src/types/local_event/local_event_debug.rs"),
    ),
    (
        "src/types/message/mod.rs",
        include_str!("../../../paxos_multi/src/types/message/mod.rs"),
    ),
    (
        "src/types/message/message_case.rs",
        include_str!("../../../paxos_multi/src/types/message/message_case.rs"),
    ),
    (
        "src/types/message/message_debug.rs",
        include_str!("../../../paxos_multi/src/types/message/message_debug.rs"),
    ),
    (
        "src/types/message/message_index.rs",
        include_str!("../../../paxos_multi/src/types/message/message_index.rs"),
    ),
    (
        "src/types/event/mod.rs",
        include_str!("../../../paxos_multi/src/types/event/mod.rs"),
    ),
    (
        "src/types/event/event_case.rs",
        include_str!("../../../paxos_multi/src/types/event/event_case.rs"),
    ),
    (
        "src/types/event/event_debug.rs",
        include_str!("../../../paxos_multi/src/types/event/event_debug.rs"),
    ),
    (
        "src/types/event/event_from.rs",
        include_str!("../../../paxos_multi/src/types/event/event_from.rs"),
    ),
    (
        "src/types/message_seq3/mod.rs",
        include_str!("../../../paxos_multi/src/types/message_seq3/mod.rs"),
    ),
    (
        "src/types/node_out/mod.rs",
        include_str!("../../../paxos_multi/src/types/node_out/mod.rs"),
    ),
    (
        "src/step/mod.rs",
        include_str!("../../../paxos_multi/src/step/mod.rs"),
    ),
    (
        "src/step/try_new_ballot.rs",
        include_str!("../../../paxos_multi/src/step/try_new_ballot.rs"),
    ),
    (
        "src/step/next_ballot.rs",
        include_str!("../../../paxos_multi/src/step/next_ballot.rs"),
    ),
    (
        "src/step/last_vote.rs",
        include_str!("../../../paxos_multi/src/step/last_vote.rs"),
    ),
    (
        "src/step/propose.rs",
        include_str!("../../../paxos_multi/src/step/propose.rs"),
    ),
    (
        "src/step/begin_ballot.rs",
        include_str!("../../../paxos_multi/src/step/begin_ballot.rs"),
    ),
    (
        "src/step/voted.rs",
        include_str!("../../../paxos_multi/src/step/voted.rs"),
    ),
    (
        "src/step/success.rs",
        include_str!("../../../paxos_multi/src/step/success.rs"),
    ),
    (
        "src/step/forget.rs",
        include_str!("../../../paxos_multi/src/step/forget.rs"),
    ),
    (
        "src/operators.rs",
        include_str!("../../../paxos_multi/src/operators.rs"),
    ),
    (
        "src/utils.rs",
        include_str!("../../../paxos_multi/src/utils.rs"),
    ),
    (
        "src/cluster/mod.rs",
        include_str!("../../../paxos_multi/src/cluster/mod.rs"),
    ),
    (
        "src/cluster/message_set.rs",
        include_str!("../../../paxos_multi/src/cluster/message_set.rs"),
    ),
    (
        "src/cluster/ballot_decree_set.rs",
        include_str!("../../../paxos_multi/src/cluster/ballot_decree_set.rs"),
    ),
    (
        "src/cluster/action.rs",
        include_str!("../../../paxos_multi/src/cluster/action.rs"),
    ),
    (
        "src/cluster/parliament_cluster_actions.rs",
        include_str!("../../../paxos_multi/src/cluster/parliament_cluster_actions.rs"),
    ),
    (
        "src/cluster/parliament_cluster_next.rs",
        include_str!("../../../paxos_multi/src/cluster/parliament_cluster_next.rs"),
    ),
    (
        "src/cluster/parliament_cluster_claims.rs",
        include_str!("../../../paxos_multi/src/cluster/parliament_cluster_claims.rs"),
    ),
];
