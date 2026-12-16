// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 99290f3235b4d14d9187e8d6a2c611d2714e9ede64e871f36574475c210cc2d8

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 204;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::NextBallot { to, b }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&b) {
                    Some(i32::from(to) * 2 + i32::from(b))
                } else {
                    None
                }
            }
            Message(MessageCase::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&b)
                    && (0..=2).contains(&pst)
                    && (-1..=1).contains(&vbal)
                    && (-1..=1).contains(&vdec)
                {
                    Some(
                        6 + i32::from(to) * 54
                            + i32::from(b) * 27
                            + i32::from(pst) * 9
                            + (i32::from(vbal) + 1) * 3
                            + (i32::from(vdec) + 1),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::BeginBallot { to, b, d }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&b) && (0..=1).contains(&d) {
                    Some(168 + i32::from(to) * 4 + i32::from(b) * 2 + i32::from(d))
                } else {
                    None
                }
            }
            Message(MessageCase::Voted { to, b, pst }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&b) && (0..=2).contains(&pst) {
                    Some(180 + i32::from(to) * 6 + i32::from(b) * 3 + i32::from(pst))
                } else {
                    None
                }
            }
            Message(MessageCase::Success { to, d }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&d) {
                    Some(198 + i32::from(to) * 2 + i32::from(d))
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
            0..=5 => Some(Message(MessageCase::NextBallot {
                to: digit(i, 2, 3, 0),
                b: digit(i, 1, 2, 0),
            })),
            6..=167 => {
                let r = i - 6;
                Some(Message(MessageCase::LastVote {
                    to: digit(r, 54, 3, 0),
                    b: digit(r, 27, 2, 0),
                    pst: digit(r, 9, 3, 0),
                    vbal: digit(r, 3, 3, -1),
                    vdec: digit(r, 1, 3, -1),
                }))
            }
            168..=179 => {
                let r = i - 168;
                Some(Message(MessageCase::BeginBallot {
                    to: digit(r, 4, 3, 0),
                    b: digit(r, 2, 2, 0),
                    d: digit(r, 1, 2, 0),
                }))
            }
            180..=197 => {
                let r = i - 180;
                Some(Message(MessageCase::Voted {
                    to: digit(r, 6, 3, 0),
                    b: digit(r, 3, 2, 0),
                    pst: digit(r, 1, 3, 0),
                }))
            }
            198..=203 => {
                let r = i - 198;
                Some(Message(MessageCase::Success {
                    to: digit(r, 2, 3, 0),
                    d: digit(r, 1, 2, 0),
                }))
            }
            _ => None,
        }
    }
}
