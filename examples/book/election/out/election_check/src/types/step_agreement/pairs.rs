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
// Content:    sha256 60f62f6d9f0e0a037e7337a33d53d20e4bb2d3070bb2e14c6999d634bf35b39f

//! The type `Pairs`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use dashmap::DashSet;
use election::{Event, Node};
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
