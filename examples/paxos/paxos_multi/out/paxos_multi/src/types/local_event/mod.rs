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
// Content:    sha256 f314275e121b1f3b5d380b2df402037775d2e11f83d38ddbaab6d3d711e6f2cb

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (ParliamentLegislator.tla:71): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `TryNewBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new_ballot(b: i32) -> Option<Self> {
        let valid = (0..=1).contains(&b);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::TryNewBallot { b: narrow(b) }))
    }

    /// The variant `Propose` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn propose(num: i32, d: i32) -> Option<Self> {
        let valid = (0..=1).contains(&num) && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Propose {
            num: narrow(num),
            d: narrow(d),
        }))
    }

    /// The variant `Forget`.
    #[must_use]
    pub fn forget() -> Self {
        Self(LocalEventCase::Forget)
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> LocalEventCase {
        self.0
    }
}
