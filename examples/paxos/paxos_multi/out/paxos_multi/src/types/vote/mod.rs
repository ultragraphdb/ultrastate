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
// Content:    sha256 0bf5681e8a9827592c097896da0fc1ff73e24350476ccebf255aaab078ff4c3c

//! The type `Vote`.

use crate::{narrow, Int};

/// `Vote` (ParliamentLegislator.tla:47).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Vote {
    /// `bal` (ParliamentLegislator.tla:47).
    pub(crate) bal: Int,
    /// `dec` (ParliamentLegislator.tla:47).
    pub(crate) dec: Int,
}

impl Vote {
    /// The record of these field values; `None` when one lies outside its set.
    #[must_use]
    pub fn try_new(bal: i32, dec: i32) -> Option<Self> {
        let valid = (-1..=1).contains(&bal) && (-1..=1).contains(&dec);
        if !valid {
            return None;
        }
        Some(Self {
            bal: narrow(bal),
            dec: narrow(dec),
        })
    }

    /// `bal` (ParliamentLegislator.tla:47).
    #[must_use]
    pub fn bal(&self) -> i32 {
        i32::from(self.bal)
    }

    /// `dec` (ParliamentLegislator.tla:47).
    #[must_use]
    pub fn dec(&self) -> i32 {
        i32::from(self.dec)
    }
}
