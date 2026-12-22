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
// Content:    sha256 3b1a10d16fc40a7783b2d48d48cbb9b29db0474522a3e60adab98e92efdba0e9

//! The type `Pairs`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashSet;
use raft::{Event, Node};
use ultrastate_tla::Oracle;

/// The state step agreement shares among its clones: the oracle, the pairs given, the pairs
/// checked, and the first disagreement.
pub(super) struct Pairs {
    pub(super) oracle: Oracle,
    pub(super) given: DashSet<(Node, Event)>,
    pub(super) shown: AtomicUsize,
    pub(super) checked: AtomicUsize,
    pub(super) failure: Mutex<Option<String>>,
}
