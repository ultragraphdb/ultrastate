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
// Content:    sha256 2dc9c672a384ec17fc8502968d4e13a9b4ff307e119ccd94418faee6f24be3f4

//! The type `Node`.

use crate::{narrow, Int, Set};

/// `Node` (ElectionNode.tla:24).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (ElectionNode.tla:24).
    pub(crate) me: Int,
    /// `vote` (ElectionNode.tla:26).
    pub(crate) vote: Int,
    /// `backers` (ElectionNode.tla:28).
    pub(crate) backers: Set,
    /// `leader` (ElectionNode.tla:28).
    pub(crate) leader: bool,
}

impl Node {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(me: i32, vote: i32, backers: Set, leader: bool) -> Option<Self> {
        let valid = (0..=2).contains(&me) && (-1..=2).contains(&vote) && (backers & !7) == 0;
        if !valid {
            return None;
        }
        Some(Self {
            me: narrow(me),
            vote: narrow(vote),
            backers,
            leader,
        })
    }

    /// `me` (ElectionNode.tla:24).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `vote` (ElectionNode.tla:26).
    #[must_use]
    pub fn vote(&self) -> i32 {
        i32::from(self.vote)
    }

    /// `backers` (ElectionNode.tla:28).
    #[must_use]
    pub fn backers(&self) -> Set {
        self.backers
    }

    /// `leader` (ElectionNode.tla:28).
    #[must_use]
    pub fn leader(&self) -> bool {
        self.leader
    }
}
