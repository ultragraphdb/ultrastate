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
// Content:    sha256 8770f0c3a781251cd9bbcf717c415b21d37f8ec9a20bfcbb4109b7e5c9c1d0f2

//! The type `Entry`.

use crate::{narrow, Int};

/// `Entry` (RaftServer.tla:35).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entry {
    /// `term` (RaftServer.tla:35).
    pub(crate) term: Int,
    /// `val` (RaftServer.tla:35).
    pub(crate) val: Int,
}

impl Entry {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(term: i32, val: i32) -> Option<Self> {
        let valid = (0..=1).contains(&term) && val == 0;
        if !valid {
            return None;
        }
        Some(Self {
            term: narrow(term),
            val: narrow(val),
        })
    }

    /// `term` (RaftServer.tla:35).
    #[must_use]
    pub fn term(&self) -> i32 {
        i32::from(self.term)
    }

    /// `val` (RaftServer.tla:35).
    #[must_use]
    pub fn val(&self) -> i32 {
        i32::from(self.val)
    }
}
