// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:31:36 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 8ea796b6736b, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 231871314d23438acfede8a814ee16950ac21f17042e1555799e3b407a18b093

//! The helpers the generated code calls.

use crate::{Int, Set};

/// `x` as a field stores it. T3 proves that every stored value lies in its domain, so the
/// fallback is never taken.
pub(crate) fn narrow(x: i32) -> Int {
    debug_assert!(Int::try_from(x).is_ok(), "a value of its domain (T3)");
    Int::try_from(x).unwrap_or(Int::MIN)
}

/// The set `{x}`; empty for an `x` no `Set` holds.
pub(crate) fn bit(x: i32) -> Set {
    let one: Set = 1;
    u32::try_from(x)
        .ok()
        .and_then(|x| one.checked_shl(x))
        .unwrap_or(0)
}

/// `x \in s`.
pub(crate) fn bit_in(x: i32, s: Set) -> bool {
    (bit(x) & s) != 0
}

/// `Cardinality(s)`.
pub(crate) fn card(s: Set) -> i32 {
    i32::try_from(s.count_ones()).unwrap_or(i32::MAX)
}

/// The value of a field at mixed-radix position `r`: digit `r / radix % len`, from `lo`.
pub(crate) fn digit(r: usize, radix: usize, len: usize, lo: i32) -> Int {
    narrow(lo + i32::try_from(r / radix % len).unwrap_or(0))
}

/// The value a CHOOSE found. T3 proves that every CHOOSE has a witness, so the fallback is
/// never taken.
pub(crate) fn witness(found: Option<i32>) -> i32 {
    debug_assert!(found.is_some(), "CHOOSE has a witness (T3)");
    found.unwrap_or(0)
}

/// `a[i]` for a function over `0..L`. T3 proves that every application lies in its domain;
/// the clamp keeps the read total.
#[expect(
    clippy::indexing_slicing,
    reason = "the index is clamped to 0..L, and L > 0 holds at compile time"
)]
pub(crate) fn at<T: Copy, const L: usize>(a: &[T; L], i: i32) -> T {
    const { assert!(L > 0) };
    a[usize::try_from(i).unwrap_or(0).min(L - 1)]
}
