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
