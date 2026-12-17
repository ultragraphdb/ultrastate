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
// Content:    sha256 228bc096e82817be9cb29dba439c704e8c3a87f9bbab88ded36db2c7d369bff1

//! The type `Node`.

use crate::{narrow, Int};

/// `Node` (RaftTransfer.tla:34).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (RaftTransfer.tla:34).
    pub(crate) me: Int,
    /// `term` (RaftTransfer.tla:36).
    pub(crate) term: Int,
    /// `leads` (RaftTransfer.tla:36).
    pub(crate) leads: bool,
    /// `target` (RaftTransfer.tla:39).
    pub(crate) target: Int,
    /// `stand` (RaftTransfer.tla:41).
    pub(crate) stand: bool,
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(me: i32, term: i32, leads: bool, target: i32, stand: bool) -> Option<Self> {
        let valid = (0..=1).contains(&me) && (0..=2).contains(&term) && (-1..=1).contains(&target);
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            term: narrow(term),
            leads,
            target: narrow(target),
            stand,
        })
    }

    /// `me` (RaftTransfer.tla:34).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `term` (RaftTransfer.tla:36).
    #[must_use]
    pub fn term(&self) -> i32 {
        i32::from(self.term)
    }

    /// `leads` (RaftTransfer.tla:36).
    #[must_use]
    pub fn leads(&self) -> bool {
        self.leads
    }

    /// `target` (RaftTransfer.tla:39).
    #[must_use]
    pub fn target(&self) -> i32 {
        i32::from(self.target)
    }

    /// `stand` (RaftTransfer.tla:41).
    #[must_use]
    pub fn stand(&self) -> bool {
        self.stand
    }
}
