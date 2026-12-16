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
// Content:    sha256 2f6351406c3a79c8ed856c426b0c3558390d586f67fb8dacafcf69cb00dfefba

//! α of `Node` (SynodPriest.tla:38): the record of its fields.

use paxos_single::Node;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Node {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        Ok(oracle.record(vec![
            ("me", self.me().alpha(oracle)?),
            ("outcome", self.outcome().alpha(oracle)?),
            ("lastTried", self.last_tried().alpha(oracle)?),
            ("prevBal", self.prev_bal().alpha(oracle)?),
            ("prevDec", self.prev_dec().alpha(oracle)?),
            ("nextBal", self.next_bal().alpha(oracle)?),
            ("status", self.status().alpha(oracle)?),
            ("prevVotes", self.prev_votes().alpha(oracle)?),
            ("quorum", self.quorum().alpha(oracle)?),
            ("voters", self.voters().alpha(oracle)?),
            ("decree", self.decree().alpha(oracle)?),
        ]))
    }
}
