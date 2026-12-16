// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 02:36:13 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla (ultrastate 8ff7e12dc89a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 6f37994cd10478a6a6fdbc9567239a696510bd442baa3c18597484bcc48a0695

//! The claims of `ParliamentCluster`.

use crate::{at, ParliamentCluster, LEGISLATOR, NO_DECREE, NUMBER};

impl ParliamentCluster {
    /// `Consistent` (ParliamentCluster.tla:68).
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
