// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 b2e6b1305d34430ea588b746da33f184e4b4f751ed01ef12e03202f8f2f5fe70

//! The type `Message`.

mod message_case;
mod message_debug;
mod message_index;
use crate::narrow;
pub use message_case::MessageCase;

/// `Message` (RaftTransfer.tla:43): a value of one of its variants, built by the checked
/// constructor of its tag and read through `case`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message(pub(crate) MessageCase);

impl Message {
    /// The variant `TimeoutNow` of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn timeout_now(to: i32, term: i32) -> Option<Self> {
        let valid = (0..=1).contains(&to) && (0..=2).contains(&term);
        if !valid {
            return None;
        }
        Some(Self(MessageCase::TimeoutNow {
            to: narrow(to),
            term: narrow(term),
        }))
    }

    /// The variant and its fields.
    #[must_use]
    pub fn case(self) -> MessageCase {
        self.0
    }
}
