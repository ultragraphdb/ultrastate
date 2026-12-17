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
// Content:    sha256 eea8c77cf85eb67ae6b1a3c937b5f12c2b21c652d03b3cb62eb321e5855e683c

//! The type `Pairs`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashSet;
use raft_transfer::{Event, Node};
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
