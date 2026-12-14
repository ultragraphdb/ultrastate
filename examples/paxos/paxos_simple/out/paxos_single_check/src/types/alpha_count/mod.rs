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
// Content:    sha256 9e1dbeeb418e1e07a1f9f3f36a4c61cd6db7da961c0c872a7c13430c703fcb32

//! The type `AlphaCount`.

mod alpha_count_display;

/// The counts of α over every value of one type: the values enumerated, the values of its TLA+
/// set by the generator's typing, the distinct α values, and the α values in the set the
/// specification names, where it names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlphaCount {
    name: String,
    values: usize,
    expected: usize,
    distinct: usize,
    in_type: Option<usize>,
}

impl AlphaCount {
    /// The counts of the type `name`: `values` enumerated of the `expected`, `distinct` α
    /// values, and `in_type` of them in the specification's set.
    #[must_use]
    pub fn new(
        name: &str,
        (values, expected): (usize, usize),
        distinct: usize,
        in_type: Option<usize>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            values,
            expected,
            distinct,
            in_type,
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
}
