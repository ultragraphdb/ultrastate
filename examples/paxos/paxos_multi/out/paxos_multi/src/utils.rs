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
// Content:    sha256 a64e041fdba19af999dc4b367bab9f557eee99b6e3873e6efbf01b09391f9ccb

//! The helpers the generated code calls.

use crate::{Int, Set};

/// `x` as a field stores it. T3 proves that every stored value lies in its domain, so the
/// fallback is never taken.
pub(crate) fn narrow(x: i32) -> Int {
    debug_assert!(Int::try_from(x).is_ok(), "a value of its domain (T3)");
    Int::try_from(x).unwrap_or(Int::MIN)
}

/// The set `{x}`. The generator admits only elements in `0..8`, so the fallback
/// is never taken.
pub(crate) fn bit(x: i32) -> Set {
    let one: Set = 1;
    let b = u32::try_from(x).ok().and_then(|x| one.checked_shl(x));
    debug_assert!(b.is_some(), "an element in 0..8");
    b.unwrap_or(0)
}

/// `x \in s`; false for an `x` no `Set` holds.
pub(crate) fn bit_in(x: i32, s: Set) -> bool {
    u32::try_from(x)
        .ok()
        .and_then(|x| s.checked_shr(x))
        .is_some_and(|r| r & 1 == 1)
}

/// `Cardinality(s)`.
pub(crate) fn card(s: Set) -> i32 {
    i32::try_from(s.count_ones()).unwrap_or(i32::MAX)
}

/// The value of a field at mixed-radix position `r`: digit `r / radix % len`, from `lo`.
pub(crate) fn digit(r: usize, radix: usize, len: usize, lo: i32) -> Int {
    narrow(lo + i32::try_from(r / radix % len).unwrap_or(0))
}

/// The set over the elements `values`, ascending, at mixed-radix position `r`: bit `j` of
/// `r / radix` holds `values[j]`. The generator passes a nonzero radix.
pub(crate) fn set_at(r: usize, radix: usize, values: &[i32]) -> Set {
    debug_assert!(radix > 0, "a nonzero radix");
    let d = r.checked_div(radix).unwrap_or(0);
    (0_u32..)
        .zip(values)
        .filter(|&(j, _)| d.checked_shr(j).is_some_and(|b| b & 1 == 1))
        .fold(0, |s, (_, &x)| s | bit(x))
}

/// The position of the set `s` over the elements `values`, ascending: bit `j` holds
/// `values[j]`. `None` when `s` holds another element.
pub(crate) fn set_index(s: Set, values: &[i32]) -> Option<i32> {
    let mut rest = s;
    let mut index = 0_i32;
    for (j, &x) in (0_u32..).zip(values) {
        if bit_in(x, s) {
            index |= 1_i32.checked_shl(j)?;
            rest &= !bit(x);
        }
    }
    (rest == 0).then_some(index)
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

/// `a[i]` to update, for `[a EXCEPT ![i] = x]` over `0..L`. The obligations prove `i` in the
/// domain, so the fallback, `None`, which leaves `a` unchanged as TLA+ does, is never taken.
pub(crate) fn at_mut<T, const L: usize>(a: &mut [T; L], i: i32) -> Option<&mut T> {
    let found = usize::try_from(i).ok().filter(|&k| k < L);
    debug_assert!(found.is_some(), "a key in the function's domain (T3)");
    found.and_then(|k| a.get_mut(k))
}
