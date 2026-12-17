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
// Content:    sha256 bf5b9e2e15c6f5a47561bb668976d08632c0cd2b723818aeba57f0415a73f64c

//! The type `Pairs`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashSet;
use raft_sessions::{Event, Node};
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
