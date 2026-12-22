// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-22 06:38:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 9a59ae3145cdc2397c57c43232048496dd2ab96c377eb0fb7e87d49c442c85e0
// Commit:     04b8e772c7e5, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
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
