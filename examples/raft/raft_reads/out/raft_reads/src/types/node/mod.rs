// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 330c8d9e52688359e83e00bea1ba1d6e502e5f172225226b3c082e9bef35055e

//! The type `Node`.

use crate::{narrow, Int, Set};

/// `Node` (RaftReads.tla:35).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (RaftReads.tla:35).
    pub(crate) me: Int,
    /// `term` (RaftReads.tla:38).
    pub(crate) term: Int,
    /// `ready` (RaftReads.tla:38).
    pub(crate) ready: Int,
    /// `sent` (RaftReads.tla:41).
    pub(crate) sent: Int,
    /// `done` (RaftReads.tla:41).
    pub(crate) done: Int,
    /// `index` (RaftReads.tla:41).
    pub(crate) index: Int,
    /// `answers` (RaftReads.tla:41).
    pub(crate) answers: Set,
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(
        me: i32,
        term: i32,
        ready: i32,
        sent: i32,
        done: i32,
        index: i32,
        answers: Set,
    ) -> Option<Self> {
        let valid = (0..=2).contains(&me)
            && (0..=1).contains(&term)
            && (0..=1).contains(&ready)
            && (0..=1).contains(&sent)
            && (0..=1).contains(&done)
            && (0..=1).contains(&index)
            && (answers & !7) == 0;
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            term: narrow(term),
            ready: narrow(ready),
            sent: narrow(sent),
            done: narrow(done),
            index: narrow(index),
            answers,
        })
    }

    /// `me` (RaftReads.tla:35).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `term` (RaftReads.tla:38).
    #[must_use]
    pub fn term(&self) -> i32 {
        i32::from(self.term)
    }

    /// `ready` (RaftReads.tla:38).
    #[must_use]
    pub fn ready(&self) -> i32 {
        i32::from(self.ready)
    }

    /// `sent` (RaftReads.tla:41).
    #[must_use]
    pub fn sent(&self) -> i32 {
        i32::from(self.sent)
    }

    /// `done` (RaftReads.tla:41).
    #[must_use]
    pub fn done(&self) -> i32 {
        i32::from(self.done)
    }

    /// `index` (RaftReads.tla:41).
    #[must_use]
    pub fn index(&self) -> i32 {
        i32::from(self.index)
    }

    /// `answers` (RaftReads.tla:41).
    #[must_use]
    pub fn answers(&self) -> Set {
        self.answers
    }
}
