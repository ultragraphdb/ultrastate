// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 8d1155c85cfce1352bfe8d6def6300a6926834e80e9ddcf0412b2e266a016b1a

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 204;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Self::NextBallot { to, b } => ((0..=2).contains(&to) && (0..=1).contains(&b))
                .then_some(i32::from(to) * 2 + i32::from(b)),
            Self::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => ((0..=2).contains(&to)
                && (0..=1).contains(&b)
                && (0..=2).contains(&pst)
                && (-1..=1).contains(&vbal)
                && (-1..=1).contains(&vdec))
            .then_some(
                6 + i32::from(to) * 54
                    + i32::from(b) * 27
                    + i32::from(pst) * 9
                    + (i32::from(vbal) + 1) * 3
                    + (i32::from(vdec) + 1),
            ),
            Self::BeginBallot { to, b, d } => {
                ((0..=2).contains(&to) && (0..=1).contains(&b) && (0..=1).contains(&d))
                    .then_some(168 + i32::from(to) * 4 + i32::from(b) * 2 + i32::from(d))
            }
            Self::Voted { to, b, pst } => {
                ((0..=2).contains(&to) && (0..=1).contains(&b) && (0..=2).contains(&pst))
                    .then_some(180 + i32::from(to) * 6 + i32::from(b) * 3 + i32::from(pst))
            }
            Self::Success { to, d } => ((0..=2).contains(&to) && (0..=1).contains(&d))
                .then_some(198 + i32::from(to) * 2 + i32::from(d)),
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        match i {
            0..=5 => Some(Self::NextBallot {
                to: digit(i, 2, 3, 0),
                b: digit(i, 1, 2, 0),
            }),
            6..=167 => {
                let r = i - 6;
                Some(Self::LastVote {
                    to: digit(r, 54, 3, 0),
                    b: digit(r, 27, 2, 0),
                    pst: digit(r, 9, 3, 0),
                    vbal: digit(r, 3, 3, -1),
                    vdec: digit(r, 1, 3, -1),
                })
            }
            168..=179 => {
                let r = i - 168;
                Some(Self::BeginBallot {
                    to: digit(r, 4, 3, 0),
                    b: digit(r, 2, 2, 0),
                    d: digit(r, 1, 2, 0),
                })
            }
            180..=197 => {
                let r = i - 180;
                Some(Self::Voted {
                    to: digit(r, 6, 3, 0),
                    b: digit(r, 3, 2, 0),
                    pst: digit(r, 1, 3, 0),
                })
            }
            198..=203 => {
                let r = i - 198;
                Some(Self::Success {
                    to: digit(r, 2, 3, 0),
                    d: digit(r, 1, 2, 0),
                })
            }
            _ => None,
        }
    }
}
