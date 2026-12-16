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
// Content:    sha256 11b9b555572f26f378a1bcbf552eb4722ea1f03ecb1da1fc3eb7d443459458a0

//! The type `AlphaCount`.

mod alpha_count_display;

/// The counts of α over every value of one type: the values enumerated, the values of its TLA+
/// set by the generator's typing, the distinct α values, the α values in the set the
/// specification names, where it names one, and the values that decoding their α value gives
/// back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlphaCount {
    name: String,
    values: usize,
    expected: usize,
    distinct: usize,
    in_type: Option<usize>,
    decoded: usize,
}

impl AlphaCount {
    /// The counts of the type `name`: `values` enumerated of the `expected`, `distinct` α
    /// values, `decoded` values that decoding gives back, and `in_type` of them in the
    /// specification's set.
    #[must_use]
    pub fn new(
        name: &str,
        (values, expected): (usize, usize),
        (distinct, decoded): (usize, usize),
        in_type: Option<usize>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            values,
            expected,
            distinct,
            in_type,
            decoded,
        }
    }

    /// The type, as Rust names it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The values enumerated.
    #[must_use]
    pub fn values(&self) -> usize {
        self.values
    }

    /// The values of the type's TLA+ set, by the generator's typing.
    #[must_use]
    pub fn expected(&self) -> usize {
        self.expected
    }

    /// The distinct α values.
    #[must_use]
    pub fn distinct(&self) -> usize {
        self.distinct
    }

    /// The α values in the set the specification names, if it names one.
    #[must_use]
    pub fn in_type(&self) -> Option<usize> {
        self.in_type
    }

    /// The values that decoding their α value gives back.
    #[must_use]
    pub fn decoded(&self) -> usize {
        self.decoded
    }
}
