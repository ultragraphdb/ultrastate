// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 1479e6c89d685f36ac20a26a380fb4037358cdf0a92a6d504f345ee2143e0abf

//! The helpers that combine values into the values of a set, an array or an `Option`.

use election::Set;

/// Every subset of `values`, integers in `0..Set::BITS`, as a `Set`: bit `x` holds `x`.
pub(super) fn subsets(values: impl IntoIterator<Item = u32>) -> Vec<Set> {
    let mut all: Vec<Set> = vec![0];
    for bit in values {
        let with: Vec<Set> = all.iter().map(|set| set | (1 << bit)).collect();
        all.extend(with);
    }
    all
}

/// `None`, and `Some` of each of `values`.
pub(super) fn options<T>(values: impl IntoIterator<Item = T>) -> Vec<Option<T>> {
    std::iter::once(None)
        .chain(values.into_iter().map(Some))
        .collect()
}
