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
