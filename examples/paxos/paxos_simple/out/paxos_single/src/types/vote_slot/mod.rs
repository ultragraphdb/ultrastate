// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 1210a5cdd274ad5dea9428eef271d7b770719b4bf9d1b110dc604805026b7059

//! The type `VoteSlot`.

use crate::Int;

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
