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
// Content:    sha256 00f8ddb8041d5547bbd2d0fbe29ce57d116f2157615e037f23170709c6f9e742

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 72;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::Check {
                to,
                from,
                term,
                read,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=2).contains(&from)
                    && (0..=1).contains(&term)
                    && (0..=1).contains(&read)
                {
                    Some(
                        i32::from(to) * 12
                            + i32::from(from) * 4
                            + i32::from(term) * 2
                            + i32::from(read),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Answer {
                to,
                from,
                term,
                read,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=2).contains(&from)
                    && (0..=1).contains(&term)
                    && (0..=1).contains(&read)
                {
                    Some(
                        36 + i32::from(to) * 12
                            + i32::from(from) * 4
                            + i32::from(term) * 2
                            + i32::from(read),
                    )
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
            0..=35 => Some(Message(MessageCase::Check {
                to: digit(i, 12, 3, 0),
                from: digit(i, 4, 3, 0),
                term: digit(i, 2, 2, 0),
                read: digit(i, 1, 2, 0),
            })),
            36..=71 => {
                let r = i - 36;
                Some(Message(MessageCase::Answer {
                    to: digit(r, 12, 3, 0),
                    from: digit(r, 4, 3, 0),
                    term: digit(r, 2, 2, 0),
                    read: digit(r, 1, 2, 0),
                }))
            }
            _ => None,
        }
    }
}
