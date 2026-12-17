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
// Content:    sha256 4bfeb04562a46839424aec62c8edc94da1d6fc7f14aadb7cbbb75116965717da

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 24;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::Snapshot { .. }) => self.index_snapshot(),
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        match i {
            0..=23 => Self::at_snapshot(i),
            _ => None,
        }
    }

    /// The position of `self` among all values of `Message` when its tag is `Snapshot`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_snapshot(self) -> Option<i32> {
        match self {
            Message(MessageCase::Snapshot {
                to,
                at: at_value,
                last,
            }) => {
                if (0..=1).contains(&to) && (0..=2).contains(&at_value) {
                    Some(
                        i32::from(to) * 12
                            + i32::from(at_value) * 4
                            + last.iter().try_fold(0_i32, |acc0, &item0| {
                                Some(
                                    acc0 * 2
                                        + (0..=1)
                                            .contains(&i32::from(item0))
                                            .then_some(i32::from(item0))?,
                                )
                            })?,
                    )
                } else {
                    None
                }
            }
        }
    }

    /// The value of `Message` tagged `Snapshot` at position `r` among those values.
    fn at_snapshot(r: usize) -> Option<Self> {
        Some(Message(MessageCase::Snapshot {
            to: digit(r, 12, 2, 0),
            at: digit(r, 4, 3, 0),
            last: [digit(r, 2, 2, 0), digit(r, 1, 2, 0)],
        }))
    }
}
