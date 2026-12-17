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
// Content:    sha256 26291aa1903cf598f81cce6d94bf7c1b30999ed709b450370f7939350499062a

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 6;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::TimeoutNow { to, term }) => {
                if (0..=1).contains(&to) && (0..=2).contains(&term) {
                    Some(i32::from(to) * 3 + i32::from(term))
                } else {
                    None
                }
            }
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        match i {
            0..=5 => Some(Message(MessageCase::TimeoutNow {
                to: digit(i, 3, 2, 0),
                term: digit(i, 1, 3, 0),
            })),
            _ => None,
        }
    }
}
