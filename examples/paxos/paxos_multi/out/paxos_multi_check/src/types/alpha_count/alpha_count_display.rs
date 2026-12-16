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
// Content:    sha256 445d03332705364f4b53d2b659dd6e95a0b1ced9786165a7764792dcd6769646

//! An `AlphaCount` as `<type>: values <n>, expected <n>, distinct <n>, in type <n or ->,
//! decoded <n>`.

use std::fmt;

use crate::AlphaCount;

impl fmt::Display for AlphaCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: values {}, expected {}, distinct {}, in type ",
            self.name, self.values, self.expected, self.distinct
        )?;
        match self.in_type {
            Some(n) => write!(f, "{n}")?,
            None => write!(f, "-")?,
        }
        write!(f, ", decoded {}", self.decoded)
    }
}
