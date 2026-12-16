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
// Content:    sha256 a5836ecee17fb1fab5ed0f846fb22e20fa0b9fa2560e904212c38ae73fde032b

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::{narrow, Set};
pub use event_case::EventCase;

/// `Event` (SynodPriest.tla:60): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `TryNewBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new_ballot(b: i32) -> Option<Self> {
        let valid = (0..=1).contains(&b);
        if !valid {
            return None;
        }
        Some(Self(EventCase::TryNewBallot { b: narrow(b) }))
    }

    /// The variant `SendNextBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_next_ballot(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(EventCase::SendNextBallot { to: narrow(to) }))
    }

    /// The variant `SendBeginBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_begin_ballot(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(EventCase::SendBeginBallot { to: narrow(to) }))
    }

    /// The variant `SendSuccess` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_success(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(EventCase::SendSuccess { to: narrow(to) }))
    }

    /// The variant `StartPolling` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn start_polling(q: Set, d: i32) -> Option<Self> {
        let valid = (q & !7) == 0 && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(EventCase::StartPolling { q, d: narrow(d) }))
    }

    /// The variant `SendLastVote`.
    #[must_use]
    pub fn send_last_vote() -> Self {
        Self(EventCase::SendLastVote)
    }

    /// The variant `SendVoted`.
    #[must_use]
    pub fn send_voted() -> Self {
        Self(EventCase::SendVoted)
    }

    /// The variant `Succeed`.
    #[must_use]
    pub fn succeed() -> Self {
        Self(EventCase::Succeed)
    }

    /// The variant `Forget`.
    #[must_use]
    pub fn forget() -> Self {
        Self(EventCase::Forget)
    }

    /// The variant `NextBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn next_ballot(to: i32, b: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&b);
        if !valid {
            return None;
        }
        Some(Self(EventCase::NextBallot {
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
        Some(Self(EventCase::LastVote {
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
        Some(Self(EventCase::BeginBallot {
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
        Some(Self(EventCase::Voted {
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
        Some(Self(EventCase::Success {
            to: narrow(to),
            d: narrow(d),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
