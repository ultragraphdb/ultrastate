// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 3a35e3c600e0821f67f3692c3463facc4b362daad298f0cafa07437248974ffe

//! The inverse of α of `Status` (ParliamentLegislator.tla:40): its string.

use paxos_multi::Status;
use ultrastate_tla::Value;

use super::string;
use crate::{Decode, DecodeError};

impl Decode for Status {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match string(value, "Status")? {
            "idle" => Ok(Status::Idle),
            "trying" => Ok(Status::Trying),
            "polling" => Ok(Status::Polling),
            _ => Err(DecodeError::new("Status", value, "a string the type lacks")),
        }
    }
}
