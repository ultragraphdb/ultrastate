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
// Content:    sha256 7c3cd2e96cb485566a603a9ae4727e41465b8a1d392afe19ee92bccefd3991d7

//! The helpers that combine values into the values of a set, an array or an `Option`.

use raft::Set;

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

/// Every array of `N` elements of `values`, the first element varying fastest.
pub(super) fn arrays<T: Copy, const N: usize>(values: impl IntoIterator<Item = T>) -> Vec<[T; N]> {
    let values: Vec<T> = values.into_iter().collect();
    let mut all = Vec::new();
    if values.is_empty() && N > 0 {
        return all;
    }
    let mut indices = [0_usize; N];
    loop {
        all.push(indices.map(|i| values[i]));
        if !advance(&mut indices, values.len()) {
            return all;
        }
    }
}

/// Moves `indices` to the next array of indices below `base`, the first fastest; `false` after
/// the last.
fn advance<const N: usize>(indices: &mut [usize; N], base: usize) -> bool {
    for index in indices.iter_mut() {
        *index += 1;
        if *index < base {
            return true;
        }
        *index = 0;
    }
    false
}
