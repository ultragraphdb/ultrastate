// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;

impl CheckCrate<'_> {
    /// The file `values/combine.rs`: the helpers `used`.
    pub(super) fn combine_file(&self, used: &[&str]) -> String {
        let mut text =
            "//! The helpers that combine values into the values of a set, an array or an \
                        `Option`.\n\n"
                .to_owned();
        if used.contains(&"subsets") {
            text.push_str(&format!("use {}::Set;\n\n", self.core));
        }
        let helpers: Vec<&str> = [
            ("subsets", SUBSETS),
            ("sets", SETS),
            ("sequences", SEQUENCES),
            ("arrays", ARRAYS),
            ("options", OPTIONS),
        ]
        .into_iter()
        .filter(|(name, _)| used.contains(name))
        .map(|(_, code)| code)
        .collect();
        text + &helpers.join("\n")
    }
}

/// The helper `subsets`.
const SUBSETS: &str =
    "/// Every subset of `values`, integers in `0..Set::BITS`, as a `Set`: bit `x` holds `x`.
pub(super) fn subsets(values: impl IntoIterator<Item = u32>) -> Vec<Set> {
    let mut all: Vec<Set> = vec![0];
    for bit in values {
        let with: Vec<Set> = all.iter().map(|set| set | (1 << bit)).collect();
        all.extend(with);
    }
    all
}
";

/// The helper `sets`.
const SETS: &str =
    "/// Each set `build` makes of a subset of `elements`, fewer than 64 of them; the subsets it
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
";

/// The helper `sequences`.
const SEQUENCES: &str = "/// Every sequence of at most `most` items of `values`, shorter first.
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
";

/// The helper `arrays`.
const ARRAYS: &str =
    "/// Every array of `N` elements of `values`, the first element varying fastest.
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
";

/// The helper `options`.
const OPTIONS: &str = "/// `None`, and `Some` of each of `values`.
pub(super) fn options<T>(values: impl IntoIterator<Item = T>) -> Vec<Option<T>> {
    std::iter::once(None).chain(values.into_iter().map(Some)).collect()
}
";
