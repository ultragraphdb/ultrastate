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
// Content:    sha256 b7535e8038e97e3fb6b7c2d3bd2e0bc626410d18912e1cb784aa6346f95751db

//! The helpers that combine values into the values of a set, an array or an `Option`.

use paxos_multi::Set;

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
