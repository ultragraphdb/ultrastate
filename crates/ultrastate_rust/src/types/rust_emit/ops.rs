// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `src/ops.rs` containing all 31 named Rocq functions with exact edge semantics plus
//! the verbatim `PLACE` (`at_mut`) helper required by `ultrastate_reads`.

use crate::CoreDomains;

const OPS_RS: &str = "\
// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the \"License\").
// SPDX-License-Identifier: Apache-2.0

//! Implementations of the 31 named Rocq functions with exact Rocq edge semantics.

/// Exact `PLACE` helper recognized by `ultrastate_reads` for array element updates.
#[inline]
pub(crate) fn at_mut<T, const L: usize>(a: &mut [T; L], i: i64) -> Option<&mut T> {
    let found = usize::try_from(i).ok().filter(|&k| k < L);
    debug_assert!(found.is_some(), \"a key in the function's domain (T3)\");
    found.and_then(|k| a.get_mut(k))
}

/// Rocq `andb`.
#[must_use]
pub const fn andb(a: bool, b: bool) -> bool { a && b }

/// Rocq `orb`.
#[must_use]
pub const fn orb(a: bool, b: bool) -> bool { a || b }

/// Rocq `negb`.
#[must_use]
pub const fn negb(a: bool) -> bool { !a }

/// Rocq `Bool.eqb`.
#[must_use]
pub const fn bool_eqb(a: bool, b: bool) -> bool { a == b }

/// Rocq `Z.add` over `i64` intermediates.
#[must_use]
pub const fn z_add(a: i64, b: i64) -> i64 { a.wrapping_add(b) }

/// Rocq `Z.sub` over `i64` intermediates.
#[must_use]
pub const fn z_sub(a: i64, b: i64) -> i64 { a.wrapping_sub(b) }

/// Floored Euclidean pair matching Rocq `Z.div` and `Z.modulo` across all four sign
/// quadrants, with `b == 0 -> (0, a)` and `i64::MIN / -1` guard.
#[must_use]
pub const fn z_div_mod(a: i64, b: i64) -> (i64, i64) {
    if b == 0 {
        return (0, a);
    }
    if a == i64::MIN && b == -1 {
        return (i64::MIN, 0);
    }
    let q = a / b;
    let r = a % b;
    if r != 0 && (r < 0) != (b < 0) {
        (q - 1, r + b)
    } else {
        (q, r)
    }
}

/// Rocq floored `Z.div`.
#[must_use]
pub const fn z_div(a: i64, b: i64) -> i64 { z_div_mod(a, b).0 }

/// Rocq floored `Z.modulo`.
#[must_use]
pub const fn z_mod(a: i64, b: i64) -> i64 { z_div_mod(a, b).1 }

/// Rocq `Z.eqb`.
#[must_use]
pub const fn z_eqb(a: i64, b: i64) -> bool { a == b }

/// Rocq `Z.leb`.
#[must_use]
pub const fn z_leb(a: i64, b: i64) -> bool { a <= b }

/// Rocq `Z.ltb`.
#[must_use]
pub const fn z_ltb(a: i64, b: i64) -> bool { a < b }

/// Rocq `nil` into a fixed buffer.
#[must_use]
pub const fn list_nil<T: Copy, const N: usize>(fill: T) -> ([T; N], usize) {
    ([fill; N], 0)
}

/// Rocq `cons` into a fixed buffer.
#[must_use]
pub fn list_cons<T: Copy, const N: usize>(head: T, tail: &[T], fill: T) -> ([T; N], usize) {
    let mut out = [fill; N];
    if N > 0 {
        out[0] = head;
        let copy_len = tail.len().min(N - 1);
        out[1..=copy_len].copy_from_slice(&tail[..copy_len]);
        (out, 1 + copy_len)
    } else {
        (out, 0)
    }
}

/// Rocq `app` (`++`) into a fixed buffer.
#[must_use]
pub fn list_app<T: Copy, const N: usize>(a: &[T], b: &[T], fill: T) -> ([T; N], usize) {
    let mut out = [fill; N];
    let la = a.len().min(N);
    out[..la].copy_from_slice(&a[..la]);
    let lb = b.len().min(N - la);
    out[la..la + lb].copy_from_slice(&b[..lb]);
    (out, la + lb)
}

/// Rocq `List.map` into a fixed buffer.
#[must_use]
pub fn list_map<A: Copy, B: Copy, const N: usize>(
    xs: &[A],
    fill: B,
    mut f: impl FnMut(A) -> B,
) -> ([B; N], usize) {
    let mut out = [fill; N];
    let n = xs.len().min(N);
    for (dst, &src) in out[..n].iter_mut().zip(xs[..n].iter()) {
        *dst = f(src);
    }
    (out, n)
}

/// Rocq `List.filter` into a fixed buffer.
#[must_use]
pub fn list_filter<T: Copy, const N: usize>(
    xs: &[T],
    fill: T,
    mut pred: impl FnMut(T) -> bool,
) -> ([T; N], usize) {
    let mut out = [fill; N];
    let mut len = 0usize;
    for &x in xs {
        if pred(x) && len < N {
            out[len] = x;
            len += 1;
        }
    }
    (out, len)
}

/// Rocq `List.forallb`.
#[must_use]
pub fn list_forallb<T: Copy>(xs: &[T], mut pred: impl FnMut(T) -> bool) -> bool {
    xs.iter().copied().all(&mut pred)
}

/// Rocq `List.existsb`.
#[must_use]
pub fn list_existsb<T: Copy>(xs: &[T], mut pred: impl FnMut(T) -> bool) -> bool {
    xs.iter().copied().any(&mut pred)
}

/// Rocq `List.flat_map` into a fixed buffer.
#[must_use]
pub fn list_flat_map<A: Copy, B: Copy, const N: usize>(
    xs: &[A],
    fill: B,
    mut f: impl FnMut(A) -> ([B; N], usize),
) -> ([B; N], usize) {
    let mut out = [fill; N];
    let mut len = 0usize;
    for &x in xs {
        let (part, plen) = f(x);
        let take = plen.min(N - len);
        out[len..len + take].copy_from_slice(&part[..take]);
        len += take;
    }
    (out, len)
}

/// Rocq `UltraState.Update.upd` on a fixed array shifted by `lo`.
#[must_use]
pub fn upd<T: Copy, const L: usize>(mut arr: [T; L], lo: i64, k: i64, v: T) -> [T; L] {
    if let Some(slot) = at_mut(&mut arr, k - lo) {
        *slot = v;
    }
    arr
}

/// Rocq `UltraState.Ranges.zr` into a fixed buffer.
#[must_use]
pub fn zr<const N: usize>(lo: i64, hi: i64) -> ([i64; N], usize) {
    let mut out = [0i64; N];
    let mut len = 0usize;
    let mut x = lo;
    while x <= hi && len < N {
        out[len] = x;
        len += 1;
        if x == hi {
            break;
        }
        x += 1;
    }
    (out, len)
}

/// Rocq `UltraState.Ranges.choose` returning `0` when no element satisfies `pred`.
#[must_use]
pub fn choose(xs: &[i64], mut pred: impl FnMut(i64) -> bool) -> i64 {
    xs.iter().copied().find(|&x| pred(x)).unwrap_or(0)
}

/// Rocq `UltraState.Majority.members` into a fixed buffer.
#[must_use]
pub fn members<const N: usize>(n: i64) -> ([i64; N], usize) {
    match n.checked_sub(1) {
        Some(hi) => zr(0, hi),
        None => ([0i64; N], 0),
    }
}

/// Rocq `UltraState.Majority.card`.
#[must_use]
pub fn card(n: i64, mut pred: impl FnMut(i64) -> bool) -> i64 {
    i64::try_from((0..n).filter(|&x| pred(x)).count()).unwrap_or(i64::MAX)
}

/// Rocq `UltraState.Majority.majb`.
#[must_use]
pub fn majb(n: i64, pred: impl FnMut(i64) -> bool) -> bool {
    let count = card(n, pred);
    match count.checked_mul(2) {
        Some(twice) => n < twice,
        None => true,
    }
}

/// Rocq `UltraState.Majority.subsetb`.
#[must_use]
pub fn subsetb(n: i64, mut a: impl FnMut(i64) -> bool, mut b: impl FnMut(i64) -> bool) -> bool {
    (0..n).all(|p| !a(p) || b(p))
}

/// Rocq `UltraState.Sequences.len`.
#[must_use]
pub fn seq_len<T>(xs: &[T]) -> i64 {
    i64::try_from(xs.len()).unwrap_or(i64::MAX)
}

/// Rocq `UltraState.Sequences.elt` (1-indexed; returns `default` when out of range).
#[must_use]
pub fn seq_elt<T: Copy>(default: T, xs: &[T], i: i64) -> T {
    if i < 1 {
        return default;
    }
    usize::try_from(i - 1)
        .ok()
        .and_then(|idx| xs.get(idx).copied())
        .unwrap_or(default)
}

/// Rocq `UltraState.Sequences.nilb`.
#[must_use]
pub const fn seq_nilb<T>(xs: &[T]) -> bool {
    xs.is_empty()
}

/// Rocq `UltraState.Tables.tabulate` into a fixed array over `lo..=hi`.
#[must_use]
pub fn tabulate<T: Copy, const L: usize>(lo: i64, fill: T, mut f: impl FnMut(i64) -> T) -> [T; L] {
    let mut out = [fill; L];
    for (idx, slot) in out.iter_mut().enumerate() {
        *slot = f(lo + i64::try_from(idx).unwrap_or(0));
    }
    out
}

/// Rocq `UltraState.Tables.look` (returns `default` when outside `lo..lo+xs.len()`).
#[must_use]
pub fn look<T: Copy>(default: T, lo: i64, xs: &[T], x: i64) -> T {
    if x < lo {
        return default;
    }
    usize::try_from(x - lo)
        .ok()
        .and_then(|idx| xs.get(idx).copied())
        .unwrap_or(default)
}
";

pub(super) fn emit_ops(_domains: &CoreDomains) -> String {
    OPS_RS.to_owned()
}
