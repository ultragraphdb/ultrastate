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
// Content:    sha256 92498ff380c4831bf198851ddd718dd1196b04a6ca451e4c0fd7adc86f1118a2

//! The type `EdgeCounts`.

/// The counts of a successor-set run: the states compared, and the successors on each side,
/// repeats included and as sets. The generated side repeats a successor two actions lead to;
/// `tla-rs` repeats one for each disjunct of `Next` that yields it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct EdgeCounts {
    states: usize,
    generated: usize,
    generated_distinct: usize,
    spec: usize,
    spec_distinct: usize,
}

impl EdgeCounts {
    /// The counts, in the order of the getters.
    #[must_use]
    pub fn new(
        states: usize,
        (generated, generated_distinct): (usize, usize),
        (spec, spec_distinct): (usize, usize),
    ) -> Self {
        Self {
            states,
            generated,
            generated_distinct,
            spec,
            spec_distinct,
        }
    }

    /// The states whose successors were compared.
    #[must_use]
    pub fn states(&self) -> usize {
        self.states
    }

    /// The successful `next` calls: the generated successors, repeats included.
    #[must_use]
    pub fn generated(&self) -> usize {
        self.generated
    }

    /// The generated successors, summed over the states as sets of values.
    #[must_use]
    pub fn generated_distinct(&self) -> usize {
        self.generated_distinct
    }

    /// The successors `tla-rs` generated, repeats included.
    #[must_use]
    pub fn spec(&self) -> usize {
        self.spec
    }

    /// The successors `tla-rs` generated, summed over the states as sets of values.
    #[must_use]
    pub fn spec_distinct(&self) -> usize {
        self.spec_distinct
    }
}
