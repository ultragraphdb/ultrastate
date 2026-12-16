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
// Content:    sha256 67e6366050f14150a3183a4e73beaffba772964ad59a56730d167055a6b8415e

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::{narrow, Set};
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (SynodPriest.tla:54): a value of one of its variants, built by the checked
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

    /// The variant `SendNextBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_next_ballot(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::SendNextBallot { to: narrow(to) }))
    }

    /// The variant `SendBeginBallot` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_begin_ballot(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::SendBeginBallot { to: narrow(to) }))
    }

    /// The variant `SendSuccess` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn send_success(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::SendSuccess { to: narrow(to) }))
    }

    /// The variant `StartPolling` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn start_polling(q: Set, d: i32) -> Option<Self> {
        let valid = (q & !7) == 0 && (0..=1).contains(&d);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::StartPolling { q, d: narrow(d) }))
    }

    /// The variant `SendLastVote`.
    #[must_use]
    pub fn send_last_vote() -> Self {
        Self(LocalEventCase::SendLastVote)
    }

    /// The variant `SendVoted`.
    #[must_use]
    pub fn send_voted() -> Self {
        Self(LocalEventCase::SendVoted)
    }

    /// The variant `Succeed`.
    #[must_use]
    pub fn succeed() -> Self {
        Self(LocalEventCase::Succeed)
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
