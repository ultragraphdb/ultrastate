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
// Content:    sha256 f02459f523cf3b1d8b939c227b6e53103fc266df7397616c43ecfaa0742276fc

//! The type `Node`.

use crate::{narrow, Int};

/// `Node` (RaftSessions.tla:36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (RaftSessions.tla:36).
    pub(crate) me: Int,
    /// `at` (RaftSessions.tla:38).
    pub(crate) at: Int,
    /// `last` (RaftSessions.tla:38).
    pub(crate) last: [Int; 2],
    /// `run` (RaftSessions.tla:41).
    pub(crate) run: bool,
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(me: i32, at_value: i32, last: [Int; 2], run: bool) -> Option<Self> {
        let valid = (0..=1).contains(&me)
            && (0..=2).contains(&at_value)
            && last
                .iter()
                .all(|&item0| (0..=1).contains(&i32::from(item0)));
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            at: narrow(at_value),
            last,
            run,
        })
    }

    /// `me` (RaftSessions.tla:36).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `at` (RaftSessions.tla:38).
    #[must_use]
    pub fn at(&self) -> i32 {
        i32::from(self.at)
    }

    /// `last` (RaftSessions.tla:38).
    #[must_use]
    pub fn last(&self) -> [Int; 2] {
        self.last
    }

    /// `run` (RaftSessions.tla:41).
    #[must_use]
    pub fn run(&self) -> bool {
        self.run
    }
}
