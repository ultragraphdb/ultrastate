// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 baf5799a6e66242711ecf72d38d49b854a56d0ac608769cc4e3370aa46b569f9

//! The helpers that combine values into the values of a set, an array or an `Option`.

use raft_reads::Set;

/// Every subset of `values`, integers in `0..Set::BITS`, as a `Set`: bit `x` holds `x`.
pub(super) fn subsets(values: impl IntoIterator<Item = u32>) -> Vec<Set> {
    let mut all: Vec<Set> = vec![0];
    for bit in values {
        let with: Vec<Set> = all.iter().map(|set| set | (1 << bit)).collect();
        all.extend(with);
    }
    all
}

/// Each set `build` makes of a subset of `elements`, fewer than 64 of them; the subsets it
/// refuses are left out.
pub(super) fn sets<T: Copy, S>(elements: &[T], build: impl Fn(Vec<T>) -> Option<S>) -> Vec<S> {
    (0..1_u64 << elements.len())
        .filter_map(|mask| {
            build(
                elements
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| (mask >> i) & 1 == 1)
                    .map(|(_, x)| *x)
                    .collect(),
            )
        })
        .collect()
}

/// Every sequence of at most `most` items of `values`, shorter first.
pub(super) fn sequences<T: Copy>(values: impl IntoIterator<Item = T>, most: usize) -> Vec<Vec<T>> {
    let values: Vec<T> = values.into_iter().collect();
    let mut all = vec![Vec::new()];
    let mut last: Vec<Vec<T>> = vec![Vec::new()];
    for _ in 0..most {
        last = last
            .iter()
            .flat_map(|q| {
                values.iter().map(move |x| {
                    let mut longer = q.clone();
                    longer.push(*x);
                    longer
                })
            })
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}
