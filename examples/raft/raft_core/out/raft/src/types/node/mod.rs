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
// Content:    sha256 0b028022977a6a91944049bc3f2995a087c94203f746bb6ac91848d6e41b9a11

//! The type `Node`.

use crate::{narrow, EntrySeq2, Int, Role, Set};

/// `Node` (RaftServer.tla:37).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (RaftServer.tla:37).
    pub(crate) me: Int,
    /// `currentTerm` (RaftServer.tla:39).
    pub(crate) current_term: Int,
    /// `votedFor` (RaftServer.tla:39).
    pub(crate) voted_for: Int,
    /// `log` (RaftServer.tla:39).
    pub(crate) log: EntrySeq2,
    /// `state` (RaftServer.tla:41).
    pub(crate) state: Role,
    /// `commitIndex` (RaftServer.tla:41).
    pub(crate) commit_index: Int,
    /// `votesGranted` (RaftServer.tla:41).
    pub(crate) votes_granted: Set,
    /// `nextIndex` (RaftServer.tla:43).
    pub(crate) next_index: [Int; 3],
    /// `matchIndex` (RaftServer.tla:43).
    pub(crate) match_index: [Int; 3],
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "a parameter per field")]
    pub fn try_new(
        me: i32,
        current_term: i32,
        voted_for: i32,
        log: EntrySeq2,
        state: Role,
        commit_index: i32,
        votes_granted: Set,
        next_index: [Int; 3],
        match_index: [Int; 3],
    ) -> Option<Self> {
        let valid = (0..=2).contains(&me)
            && (0..=1).contains(&current_term)
            && (-1..=2).contains(&voted_for)
            && (0..=2).contains(&commit_index)
            && (votes_granted & !7) == 0
            && next_index
                .iter()
                .all(|&item0| (1..=3).contains(&i32::from(item0)))
            && match_index
                .iter()
                .all(|&item0| (0..=2).contains(&i32::from(item0)));
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            current_term: narrow(current_term),
            voted_for: narrow(voted_for),
            log,
            state,
            commit_index: narrow(commit_index),
            votes_granted,
            next_index,
            match_index,
        })
    }

    /// `me` (RaftServer.tla:37).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `currentTerm` (RaftServer.tla:39).
    #[must_use]
    pub fn current_term(&self) -> i32 {
        i32::from(self.current_term)
    }

    /// `votedFor` (RaftServer.tla:39).
    #[must_use]
    pub fn voted_for(&self) -> i32 {
        i32::from(self.voted_for)
    }

    /// `log` (RaftServer.tla:39).
    #[must_use]
    pub fn log(&self) -> EntrySeq2 {
        self.log
    }

    /// `state` (RaftServer.tla:41).
    #[must_use]
    pub fn state(&self) -> Role {
        self.state
    }

    /// `commitIndex` (RaftServer.tla:41).
    #[must_use]
    pub fn commit_index(&self) -> i32 {
        i32::from(self.commit_index)
    }

    /// `votesGranted` (RaftServer.tla:41).
    #[must_use]
    pub fn votes_granted(&self) -> Set {
        self.votes_granted
    }

    /// `nextIndex` (RaftServer.tla:43).
    #[must_use]
    pub fn next_index(&self) -> [Int; 3] {
        self.next_index
    }

    /// `matchIndex` (RaftServer.tla:43).
    #[must_use]
    pub fn match_index(&self) -> [Int; 3] {
        self.match_index
    }
}
