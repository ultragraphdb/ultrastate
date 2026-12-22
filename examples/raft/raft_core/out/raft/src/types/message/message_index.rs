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
// Content:    sha256 50f573ca76b6427d3db7c8a960179d72ad874ad17458dec4d6674490975ef58c

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Entry, EntrySeq1, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 1224;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::RequestVote {
                to,
                term,
                candidate_id,
                last_log_index,
                last_log_term,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&term)
                    && (0..=2).contains(&candidate_id)
                    && (0..=2).contains(&last_log_index)
                    && (0..=1).contains(&last_log_term)
                {
                    Some(
                        i32::from(to) * 36
                            + i32::from(term) * 18
                            + i32::from(candidate_id) * 6
                            + i32::from(last_log_index) * 2
                            + i32::from(last_log_term),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::RequestVoteResponse { .. }) => self.index_request_vote_response(),
            Message(MessageCase::AppendEntries { .. }) => self.index_append_entries(),
            Message(MessageCase::AppendEntriesResponse { .. }) => {
                self.index_append_entries_response()
            }
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        let found = Self::at_index(i);
        debug_assert!(
            found.is_some() || i >= Self::COUNT,
            "a value at every position below COUNT"
        );
        found
    }

    /// The value of `Message` at position `i`; `None` from `Message::COUNT` on.
    fn at_index(i: usize) -> Option<Self> {
        match i {
            0..=107 => Some(Message(MessageCase::RequestVote {
                to: digit(i, 36, 3, 0),
                term: digit(i, 18, 2, 0),
                candidate_id: digit(i, 6, 3, 0),
                last_log_index: digit(i, 2, 3, 0),
                last_log_term: digit(i, 1, 2, 0),
            })),
            108..=143 => Self::at_request_vote_response(i - 108),
            144..=1115 => Self::at_append_entries(i - 144),
            1116..=1223 => Self::at_append_entries_response(i - 1116),
            _ => None,
        }
    }

    /// The position of `self` among all values of `Message` when its tag is `RequestVoteResponse`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_request_vote_response(self) -> Option<i32> {
        match self {
            Message(MessageCase::RequestVoteResponse {
                to,
                from,
                term,
                vote_granted,
            }) => {
                if (0..=2).contains(&to) && (0..=2).contains(&from) && (0..=1).contains(&term) {
                    Some(
                        108 + i32::from(to) * 12
                            + i32::from(from) * 4
                            + i32::from(term) * 2
                            + i32::from(vote_granted),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::RequestVote { .. })
            | Message(MessageCase::AppendEntries { .. })
            | Message(MessageCase::AppendEntriesResponse { .. }) => None,
        }
    }

    /// The value of `Message` tagged `RequestVoteResponse` at position `r` among those values.
    fn at_request_vote_response(r: usize) -> Option<Self> {
        Some(Message(MessageCase::RequestVoteResponse {
            to: digit(r, 12, 3, 0),
            from: digit(r, 4, 3, 0),
            term: digit(r, 2, 2, 0),
            vote_granted: r % 2 == 1,
        }))
    }

    /// The position of `self` among all values of `Message` when its tag is `AppendEntries`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_append_entries(self) -> Option<i32> {
        match self {
            Message(MessageCase::AppendEntries {
                to,
                term,
                leader_id,
                prev_log_index,
                prev_log_term,
                entries,
                leader_commit,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&term)
                    && (0..=2).contains(&leader_id)
                    && (0..=2).contains(&prev_log_index)
                    && (0..=1).contains(&prev_log_term)
                    && (0..=2).contains(&leader_commit)
                {
                    Some(
                        144 + i32::from(to) * 324
                            + i32::from(term) * 162
                            + i32::from(leader_id) * 54
                            + i32::from(prev_log_index) * 18
                            + i32::from(prev_log_term) * 9
                            + entries.iter().try_fold(0_i32, |acc0, item0| {
                                Some(
                                    acc0 * 2
                                        + ((0..=1)
                                            .contains(&item0.term())
                                            .then_some(item0.term())?
                                            + (item0.val() == 0).then_some(0)?)
                                        + 1,
                                )
                            })? * 3
                            + i32::from(leader_commit),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::RequestVote { .. })
            | Message(MessageCase::RequestVoteResponse { .. })
            | Message(MessageCase::AppendEntriesResponse { .. }) => None,
        }
    }

    /// The value of `Message` tagged `AppendEntries` at position `r` among those values.
    fn at_append_entries(r: usize) -> Option<Self> {
        Some(Message(MessageCase::AppendEntries {
            to: digit(r, 324, 3, 0),
            term: digit(r, 162, 2, 0),
            leader_id: digit(r, 54, 3, 0),
            prev_log_index: digit(r, 18, 3, 0),
            prev_log_term: digit(r, 9, 2, 0),
            entries: {
                let d0 = r / 3 % 3;
                match d0 {
                    0 => EntrySeq1::try_from_items([])?,
                    _ => EntrySeq1::try_from_items([Entry {
                        term: digit(d0 - 1, 1, 2, 0),
                        val: digit(d0 - 1, 1, 1, 0),
                    }])?,
                }
            },
            leader_commit: digit(r, 1, 3, 0),
        }))
    }

    /// The position of `self` among all values of `Message` when its tag is `AppendEntriesResponse`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_append_entries_response(self) -> Option<i32> {
        match self {
            Message(MessageCase::AppendEntriesResponse {
                to,
                from,
                term,
                success,
                match_index,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=2).contains(&from)
                    && (0..=1).contains(&term)
                    && (0..=2).contains(&match_index)
                {
                    Some(
                        1116 + i32::from(to) * 36
                            + i32::from(from) * 12
                            + i32::from(term) * 6
                            + i32::from(success) * 3
                            + i32::from(match_index),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::RequestVote { .. })
            | Message(MessageCase::RequestVoteResponse { .. })
            | Message(MessageCase::AppendEntries { .. }) => None,
        }
    }

    /// The value of `Message` tagged `AppendEntriesResponse` at position `r` among those values.
    fn at_append_entries_response(r: usize) -> Option<Self> {
        Some(Message(MessageCase::AppendEntriesResponse {
            to: digit(r, 36, 3, 0),
            from: digit(r, 12, 3, 0),
            term: digit(r, 6, 2, 0),
            success: r / 3 % 2 == 1,
            match_index: digit(r, 1, 3, 0),
        }))
    }
}
