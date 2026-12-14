// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 04:36:43 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 4023ec25d366, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 43222d4ebe4479dcd4962d8f222ba9c61b7b770c651161067339c6be04a80dc5

//! The run of α on the generated types of `paxos_single`, against `tla-rs`. A process of its own:
//! the oracle's model is the one model the process holds.

use paxos_single_check::{run, CheckArgs, CheckMode};

/// α of each node's initial state is `InitNode`'s, and α maps the values of each type of at most
/// 2^16 values the crate builds to distinct values, each in the type's TLA+ set where the
/// specification names one.
#[test]
fn alpha_agrees_with_init_node_and_is_injective() {
    let args = CheckArgs::parse(&["alpha".to_owned()]).unwrap();
    let report = run(&args).unwrap();
    assert_eq!(report.mode(), CheckMode::Alpha);
    let check = report.alpha().unwrap();
    assert!(check.init_nodes_compared() > 0, "{report}");
    assert!(!check.counts().is_empty(), "{report}");
    assert!(report.passes(), "{report}");
}
