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
// Content:    sha256 5ff83fe8d10cced8879ee80c16d087f151c07e436ed3b5f4b8704db459849c81

//! The type `VoteSlot`.

use crate::{narrow, Int};

/// `VoteSlot` (SynodPriest.tla:36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VoteSlot {
    /// `got` (SynodPriest.tla:36).
    pub(crate) got: bool,
    /// `bal` (SynodPriest.tla:36).
    pub(crate) bal: Int,
    /// `dec` (SynodPriest.tla:36).
    pub(crate) dec: Int,
}

impl VoteSlot {
    /// The record of these field values; `None` unless each lies in its set or the record is
    /// `NoVote`.
    #[must_use]
    pub fn try_new(got: bool, bal: i32, dec: i32) -> Option<Self> {
        let valid = (got && (-1..=1).contains(&bal) && (-1..=1).contains(&dec))
            || (!got && bal == -1 && dec == -1);
        if !valid {
            return None;
        }
        Some(Self {
            got,
            bal: narrow(bal),
            dec: narrow(dec),
        })
    }

    /// `got` (SynodPriest.tla:36).
    #[must_use]
    pub fn got(&self) -> bool {
        self.got
    }

    /// `bal` (SynodPriest.tla:36).
    #[must_use]
    pub fn bal(&self) -> i32 {
        i32::from(self.bal)
    }

    /// `dec` (SynodPriest.tla:36).
    #[must_use]
    pub fn dec(&self) -> i32 {
        i32::from(self.dec)
    }
}
