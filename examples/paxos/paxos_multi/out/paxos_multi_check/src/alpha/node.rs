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
// Content:    sha256 1107689a188c834d3a34a6a336d0a73b0fcbcbcb04e716e2cd2b907d1bc944f6

//! α of `Node` (ParliamentLegislator.tla:50): the record of its fields.

use paxos_multi::Node;
use ultrastate_tla::{Oracle, OracleError, Value};

use crate::Alpha;

impl Alpha for Node {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        Ok(oracle.record(vec![
            ("me", self.me().alpha(oracle)?),
            ("outcome", self.outcome().alpha(oracle)?),
            ("lastTried", self.last_tried().alpha(oracle)?),
            ("nextBal", self.next_bal().alpha(oracle)?),
            ("prevBal", self.prev_bal().alpha(oracle)?),
            ("prevDec", self.prev_dec().alpha(oracle)?),
            ("status", self.status().alpha(oracle)?),
            ("senders", self.senders().alpha(oracle)?),
            ("maxVote", self.max_vote().alpha(oracle)?),
            ("quorum", self.quorum().alpha(oracle)?),
            ("decree", self.decree().alpha(oracle)?),
            ("voters", self.voters().alpha(oracle)?),
        ]))
    }
}
