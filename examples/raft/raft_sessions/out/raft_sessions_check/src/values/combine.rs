// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 5de69a256fac1df4fff32c692305cca6d47c7351153aacb9347c3bd8cdf191e5

//! The helpers that combine values into the values of a set, an array or an `Option`.

use raft_sessions::Set;

/// Every subset of `values`, integers in `0..Set::BITS`, as a `Set`: bit `x` holds `x`.
pub(super) fn subsets(values: impl IntoIterator<Item = u32>) -> Vec<Set> {
    let mut all: Vec<Set> = vec![0];
    for bit in values {
        let with: Vec<Set> = all.iter().map(|set| set | (1 << bit)).collect();
        all.extend(with);
    }
    all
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

/// `None`, and `Some` of each of `values`.
pub(super) fn options<T>(values: impl IntoIterator<Item = T>) -> Vec<Option<T>> {
    std::iter::once(None)
        .chain(values.into_iter().map(Some))
        .collect()
}
