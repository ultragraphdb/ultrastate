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
// Content:    sha256 6862b5379a2cb00156cb97a194e54f04f64df4c1d87e03b5cca08547d36f074b

//! The type `Message`.

mod message_case;
mod message_debug;
mod message_index;
use crate::narrow;
pub use message_case::MessageCase;

/// `Message` (SynodPriest.tla:46): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message(pub(crate) MessageCase);

impl Message {
    /// The variant `NextBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn next_ballot(to: i32, b: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&b);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::NextBallot {
            to: narrow(to),
            b: narrow(b),
        }))
    }

    /// The variant `LastVote` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn last_vote(to: i32, b: i32, pst: i32, vbal: i32, vdec: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&b)
            && (0..=2).contains(&pst)
            && (-1..=1).contains(&vbal)
            && (-1..=1).contains(&vdec);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::LastVote {
            to: narrow(to),
            b: narrow(b),
            pst: narrow(pst),
            vbal: narrow(vbal),
            vdec: narrow(vdec),
        }))
    }

    /// The variant `BeginBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn begin_ballot(to: i32, b: i32, d: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&b) && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::BeginBallot {
            to: narrow(to),
            b: narrow(b),
            d: narrow(d),
        }))
    }

    /// The variant `Voted` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn voted(to: i32, b: i32, pst: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&b) && (0..=2).contains(&pst);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::Voted {
            to: narrow(to),
            b: narrow(b),
            pst: narrow(pst),
        }))
    }

    /// The variant `Success` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn success(to: i32, d: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::Success {
            to: narrow(to),
            d: narrow(d),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> MessageCase {
        self.0
    }
}
