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
// Content:    sha256 f081dc99257e082a106438446055b8307b0a6d0acfc71a4855cd69aa9216a7e8

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::{narrow, Int, Set, Vote};
pub use event_case::EventCase;

/// `Event` (ParliamentLegislator.tla:76): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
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

    /// The variant `Propose` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn propose(num: i32, d: i32) -> Option<Self> {
        let valid = (0..=1).contains(&num) && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Propose {
            num: narrow(num),
            d: narrow(d),
        }))
    }

    /// The variant `Forget`.
    #[must_use]
    pub fn forget() -> Self {
        Self(EventCase::Forget)
    }

    /// The variant `NextBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn next_ballot(to: i32, b: i32, n: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&b) && (-1..=1).contains(&n);
        if !valid {
            return None;
        }
        Some(Self(EventCase::NextBallot {
            to: narrow(to),
            b: narrow(b),
            n: narrow(n),
        }))
    }

    /// The variant `LastVote` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn last_vote(to: i32, b: i32, pst: i32, vote: [Vote; 2], known: [Int; 2]) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&b)
            && (0..=2).contains(&pst)
            && known
                .iter()
                .all(|&item0| (-1..=1).contains(&i32::from(item0)));
        if !valid {
            return None;
        }
        Some(Self(EventCase::LastVote {
            to: narrow(to),
            b: narrow(b),
            pst: narrow(pst),
            vote,
            known,
        }))
    }

    /// The variant `BeginBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn begin_ballot(to: i32, b: i32, q: Set, num: i32, d: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&b)
            && (q & !7) == 0
            && (0..=1).contains(&num)
            && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(EventCase::BeginBallot {
            to: narrow(to),
            b: narrow(b),
            q,
            num: narrow(num),
            d: narrow(d),
        }))
    }

    /// The variant `Voted` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn voted(to: i32, b: i32, num: i32, pst: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to)
            && (0..=1).contains(&b)
            && (0..=1).contains(&num)
            && (0..=2).contains(&pst);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Voted {
            to: narrow(to),
            b: narrow(b),
            num: narrow(num),
            pst: narrow(pst),
        }))
    }

    /// The variant `Success` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn success(to: i32, num: i32, d: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=1).contains(&num) && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Success {
            to: narrow(to),
            num: narrow(num),
            d: narrow(d),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
