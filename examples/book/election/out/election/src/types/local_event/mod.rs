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
// Content:    sha256 52a01e13597404c54578fa2a625f58348887f876058dc42b94cfcd6509ed4be7

//! The type `LocalEvent`.

mod local_event_case;
mod local_event_debug;
use crate::narrow;
pub use local_event_case::LocalEventCase;

/// `LocalEvent` (ElectionNode.tla:31): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalEvent(pub(crate) LocalEventCase);

impl LocalEvent {
    /// The variant `Campaign` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn campaign(to: i32) -> Option<Self> {
        let valid = (0..=2).contains(&to);
        if !valid {
            return None;
        }
        Some(Self(LocalEventCase::Campaign { to: narrow(to) }))
    }

    /// The variant `Win`.
    #[must_use]
    pub fn win() -> Self {
        Self(LocalEventCase::Win)
    }

    /// The variant `Crash`.
    #[must_use]
    pub fn crash() -> Self {
        Self(LocalEventCase::Crash)
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> LocalEventCase {
        self.0
    }
}
