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
// Content:    sha256 34004f063e9fb85a3c13c3c34c8899099a84c20829b227c0f49d46c104a54823

//! The claims of `SynodCluster`.

use crate::{at, SynodCluster, NO_DECREE, PRIEST};

impl SynodCluster {
    /// `Consistent` (SynodCluster.tla:54).
    #[must_use]
    pub fn consistent(&self) -> bool {
        PRIEST.iter().copied().all(|p| {
            PRIEST.iter().copied().all(|q| {
                !((i32::from(at(&self.nodes, p).outcome) != NO_DECREE)
                    && (i32::from(at(&self.nodes, q).outcome) != NO_DECREE))
                    || (i32::from(at(&self.nodes, p).outcome)
                        == i32::from(at(&self.nodes, q).outcome))
            })
        })
    }
}
