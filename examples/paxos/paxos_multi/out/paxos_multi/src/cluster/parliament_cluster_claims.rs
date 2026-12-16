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
// Content:    sha256 1ba89cc9a7e327747280624b28aa694315fc191bf40d0390f7822fb1dc9d8171

//! The claims of `ParliamentCluster`.

use crate::{at, ParliamentCluster, LEGISLATOR, NO_DECREE, NUMBER};

impl ParliamentCluster {
    /// `Consistent` (ParliamentCluster.tla:71).
    #[must_use]
    pub fn consistent(&self) -> bool {
        LEGISLATOR.iter().copied().all(|p| {
            LEGISLATOR.iter().copied().all(|q| {
                NUMBER.iter().copied().all(|i| {
                    !((i32::from(at(&at(&self.nodes, p).outcome, i)) != NO_DECREE)
                        && (i32::from(at(&at(&self.nodes, q).outcome, i)) != NO_DECREE))
                        || (i32::from(at(&at(&self.nodes, p).outcome, i))
                            == i32::from(at(&at(&self.nodes, q).outcome, i)))
                })
            })
        })
    }
}
