// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 ff17d7506016cd4f3904aa8dd1e3514ca5545c0084f59eb503ddc6c847f82b83

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, set_at, set_index, Message, MessageCase, Vote};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 13380;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::NextBallot { to, b, n }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&b) && (-1..=1).contains(&n) {
                    Some(i32::from(to) * 6 + i32::from(b) * 3 + (i32::from(n) + 1))
                } else {
                    None
                }
            }
            Message(MessageCase::LastVote { .. }) => self.index_last_vote(),
            Message(MessageCase::BeginBallot { .. }) => self.index_begin_ballot(),
            Message(MessageCase::Voted { to, b, num, pst }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&b)
                    && (0..=1).contains(&num)
                    && (0..=2).contains(&pst)
                {
                    Some(
                        13332
                            + i32::from(to) * 12
                            + i32::from(b) * 6
                            + i32::from(num) * 3
                            + i32::from(pst),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Success { to, num, d }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&num) && (0..=1).contains(&d) {
                    Some(13368 + i32::from(to) * 4 + i32::from(num) * 2 + i32::from(d))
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
            0..=17 => Some(Message(MessageCase::NextBallot {
                to: digit(i, 6, 3, 0),
                b: digit(i, 3, 2, 0),
                n: digit(i, 1, 3, -1),
            })),
            18..=13139 => Self::at_last_vote(i - 18),
            13140..=13331 => Self::at_begin_ballot(i - 13140),
            13332..=13367 => {
                let r = i - 13332;
                Some(Message(MessageCase::Voted {
                    to: digit(r, 12, 3, 0),
                    b: digit(r, 6, 2, 0),
                    num: digit(r, 3, 2, 0),
                    pst: digit(r, 1, 3, 0),
                }))
            }
            13368..=13379 => {
                let r = i - 13368;
                Some(Message(MessageCase::Success {
                    to: digit(r, 4, 3, 0),
                    num: digit(r, 2, 2, 0),
                    d: digit(r, 1, 2, 0),
                }))
            }
            _ => None,
        }
    }

    /// The position of `self` among all values of `Message` when its tag is `LastVote`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_last_vote(self) -> Option<i32> {
        match self {
            Message(MessageCase::LastVote {
                to,
                b,
                pst,
                vote,
                known,
            }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&b) && (0..=2).contains(&pst) {
                    Some(
                        18 + i32::from(to) * 4374
                            + i32::from(b) * 2187
                            + i32::from(pst) * 729
                            + vote.iter().try_fold(0_i32, |acc0, &item0| {
                                Some(
                                    acc0 * 9
                                        + ((-1..=1)
                                            .contains(&item0.bal())
                                            .then(|| item0.bal() + 1)?
                                            * 3
                                            + (-1..=1)
                                                .contains(&item0.dec())
                                                .then(|| item0.dec() + 1)?),
                                )
                            })? * 9
                            + known.iter().try_fold(0_i32, |acc0, &item0| {
                                Some(
                                    acc0 * 3
                                        + (-1..=1)
                                            .contains(&i32::from(item0))
                                            .then(|| i32::from(item0) + 1)?,
                                )
                            })?,
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::NextBallot { .. })
            | Message(MessageCase::BeginBallot { .. })
            | Message(MessageCase::Voted { .. })
            | Message(MessageCase::Success { .. }) => None,
        }
    }

    /// The value of `Message` tagged `LastVote` at position `r` among those values.
    fn at_last_vote(r: usize) -> Option<Self> {
        Some(Message(MessageCase::LastVote {
            to: digit(r, 4374, 3, 0),
            b: digit(r, 2187, 2, 0),
            pst: digit(r, 729, 3, 0),
            vote: [
                Vote {
                    bal: digit(r, 243, 3, -1),
                    dec: digit(r, 81, 3, -1),
                },
                Vote {
                    bal: digit(r, 27, 3, -1),
                    dec: digit(r, 9, 3, -1),
                },
            ],
            known: [digit(r, 3, 3, -1), digit(r, 1, 3, -1)],
        }))
    }

    /// The position of `self` among all values of `Message` when its tag is `BeginBallot`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_begin_ballot(self) -> Option<i32> {
        match self {
            Message(MessageCase::BeginBallot { to, b, q, num, d }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&b)
                    && (0..=1).contains(&num)
                    && (0..=1).contains(&d)
                {
                    Some(
                        13140
                            + i32::from(to) * 64
                            + i32::from(b) * 32
                            + set_index(q, &[0, 1, 2])? * 4
                            + i32::from(num) * 2
                            + i32::from(d),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::NextBallot { .. })
            | Message(MessageCase::LastVote { .. })
            | Message(MessageCase::Voted { .. })
            | Message(MessageCase::Success { .. }) => None,
        }
    }

    /// The value of `Message` tagged `BeginBallot` at position `r` among those values.
    fn at_begin_ballot(r: usize) -> Option<Self> {
        Some(Message(MessageCase::BeginBallot {
            to: digit(r, 64, 3, 0),
            b: digit(r, 32, 2, 0),
            q: set_at(r, 4, &[0, 1, 2]),
            num: digit(r, 2, 2, 0),
            d: digit(r, 1, 2, 0),
        }))
    }
}
