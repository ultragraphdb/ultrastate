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
// Content:    sha256 e3b067635bfcb3a29757ccc463db914e78a3a4b486077a1d00d768cf8c9cf6a9

//! α of `MessageSet` (SynodCluster.tla:17): the set of its elements.

use paxos_single::MessageSet;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for MessageSet {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let elements = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        oracle.set(elements)
    }
}
