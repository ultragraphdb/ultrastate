// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 04:36:43 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 4023ec25d366, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 75e5f378a9d402a3d1fc0b69d8a8744340791a3a740ba0011a5f1243109e83ed

//! An `AlphaCount` as `<type>: values <n>, expected <n>, distinct <n>, in type <n or ->`.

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
            Some(n) => write!(f, "{n}"),
            None => write!(f, "-"),
        }
    }
}
