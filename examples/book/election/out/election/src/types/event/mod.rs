// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 eec37a26c50159f1801bebb846193ffb92629d117ec250ac49297e5f1f50a318

//! The type `Event`.

mod event_case;
mod event_debug;
mod event_from;
use crate::narrow;
pub use event_case::EventCase;

/// `Event` (ElectionNode.tla:32): a value of one of its variants, built by the checked constructor
/// of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event(pub(crate) EventCase);

impl Event {
    /// The variant `Campaign` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn campaign(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Campaign { to: narrow(to) }))
    }

    /// The variant `Win`.
    #[must_use]
    pub fn win() -> Self {
        Self(EventCase::Win)
    }

    /// The variant `Crash`.
    #[must_use]
    pub fn crash() -> Self {
        Self(EventCase::Crash)
    }

    /// The variant `Ask` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn ask(to: i32, from: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=2).contains(&from);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Ask {
            to: narrow(to),
            from: narrow(from),
        }))
    }

    /// The variant `Grant` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn grant(to: i32, from: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to) && (0..=2).contains(&from);
        if !valid {
            return None;
        }
        Some(Self(EventCase::Grant {
            to: narrow(to),
            from: narrow(from),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> EventCase {
        self.0
    }
}
