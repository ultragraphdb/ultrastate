// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The helpers a generated crate may call. The generator prints each only where it is used.

/// Each helper's name and code, for sets of `set_bits` bits. A helper may call one listed
/// before it: `digit` calls `narrow`.
pub(crate) fn helpers(set_bits: u32) -> [(&'static str, String); 9] {
    [
        (
            "narrow",
            "/// `x` as a field stores it. T3 proves that every stored value lies in its domain, so the\n\
             /// fallback is never taken.\nfn narrow(x: i32) -> Int {\n    \
             debug_assert!(Int::try_from(x).is_ok(), \"a value of its domain (T3)\");\n    \
             Int::try_from(x).unwrap_or(Int::MIN)\n}\n"
                .into(),
        ),
        (
            "bit",
            format!(
                "/// The set `{{x}}`. The generator admits only elements in `0..{set_bits}`, so the fallback\n\
                 /// is never taken.\nfn bit(x: i32) -> Set {{\n    \
                 let one: Set = 1;\n    let b = u32::try_from(x).ok().and_then(|x| one.checked_shl(x));\n    \
                 debug_assert!(b.is_some(), \"an element in 0..{set_bits}\");\n    b.unwrap_or(0)\n}}\n"
            ),
        ),
        (
            "bit_in",
            "/// `x \\in s`; false for an `x` no `Set` holds.\n\
             fn bit_in(x: i32, s: Set) -> bool {\n    \
             u32::try_from(x).ok().and_then(|x| s.checked_shr(x)).is_some_and(|r| r & 1 == 1)\n}\n"
                .into(),
        ),
        (
            "bits",
            format!(
                "/// The elements of `s`, least first.\nfn bits(s: Set) -> impl Iterator<Item = i32> {{\n    \
                 (0..{set_bits}u8).filter(move |&i| ((s >> i) & 1) == 1).map(i32::from)\n}}\n"
            ),
        ),
        (
            "card",
            "/// `Cardinality(s)`.\nfn card(s: Set) -> i32 {\n    \
             i32::try_from(s.count_ones()).unwrap_or(i32::MAX)\n}\n"
                .into(),
        ),
        (
            "digit",
            "/// The value of a field at mixed-radix position `r`: digit `r / radix % len`, from `lo`.\n\
             fn digit(r: usize, radix: usize, len: usize, lo: i32) -> Int {\n    \
             narrow(lo + i32::try_from(r / radix % len).unwrap_or(0))\n}\n"
                .into(),
        ),
        (
            "witness",
            "/// The value a CHOOSE found. T3 proves that every CHOOSE has a witness, so the fallback is\n\
             /// never taken.\nfn witness(found: Option<i32>) -> i32 {\n    \
             debug_assert!(found.is_some(), \"CHOOSE has a witness (T3)\");\n    found.unwrap_or(0)\n}\n"
                .into(),
        ),
        (
            "at",
            "/// `a[i]` for a function over `0..L`. T3 proves that every application lies in its domain;\n\
             /// the clamp keeps the read total.\n\
             #[expect(clippy::indexing_slicing, reason = \"the index is clamped to 0..L, and L > 0 holds at compile time\")]\n\
             fn at<T: Copy, const L: usize>(a: &[T; L], i: i32) -> T {\n    \
             const { assert!(L > 0) };\n    a[usize::try_from(i).unwrap_or(0).min(L - 1)]\n}\n"
                .into(),
        ),
        (
            "at_mut",
            "/// `a[i]` to update, for `[a EXCEPT ![i] = x]` over `0..L`. The obligations prove `i` in the\n\
             /// domain, so the fallback, `None`, which leaves `a` unchanged as TLA+ does, is never taken.\n\
             fn at_mut<T, const L: usize>(a: &mut [T; L], i: i32) -> Option<&mut T> {\n    \
             let found = usize::try_from(i).ok().filter(|&k| k < L);\n    \
             debug_assert!(found.is_some(), \"a key in the function's domain (T3)\");\n    \
             found.and_then(|k| a.get_mut(k))\n}\n"
                .into(),
        ),
    ]
}
