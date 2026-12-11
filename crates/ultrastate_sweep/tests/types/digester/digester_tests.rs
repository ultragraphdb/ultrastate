// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the digest's tests of
// `longshore_common`), Apache-2.0.

//! The digester tells lengths, orders and widths apart, in two lanes: an
//! FNV fold of each word mixed by murmur3's fmix64 finalizer, and the same
//! fold of each word mixed by splitmix64's finalizer.

use std::hash::Hasher;
use ultrastate_sweep::Digester;

fn of(parts: &[&[u8]]) -> u128 {
    let mut d = Digester::new();
    for p in parts {
        d.add(*p);
    }
    d.digest()
}

#[test]
fn the_digester_tells_lengths_and_orders_apart() {
    assert_eq!(of(&[b"abc"]), of(&[b"abc"]));
    assert_ne!(of(&[&[1]]), of(&[&[1, 0]]));
    assert_ne!(of(&[b"ab", b"c"]), of(&[b"a", b"bc"]));
    assert_ne!(of(&[b"ab", b"cd"]), of(&[b"cd", b"ab"]));
    assert_ne!(of(&[b"abcdefgh"]), of(&[b"abcdefgh", b""]));
    let wide = of(&[&[0u8; 4096]]);
    assert_ne!(wide >> 64, wide & u128::from(u64::MAX), "two lanes");
}

/// The digest of what `f` gives a fresh digester.
fn word(f: impl Fn(&mut Digester)) -> u128 {
    let mut d = Digester::new();
    f(&mut d);
    d.digest()
}

#[test]
fn every_width_of_integer_is_one_word() {
    let seven = word(|d| d.write_u64(7));
    assert_eq!(word(|d| d.write_u8(7)), seven);
    assert_eq!(word(|d| d.write_u16(7)), seven);
    assert_eq!(word(|d| d.write_u32(7)), seven);
    assert_eq!(word(|d| d.write_usize(7)), seven);
    assert_ne!(word(|d| d.write_u128(7)), seven, "two words");
    assert_ne!(word(|d| d.write_u128(7 << 64)), word(|d| d.write_u128(7)));
}

#[test]
fn a_digester_given_nothing_is_the_default_and_finishes_to_its_lanes() {
    let d = Digester::default();
    assert_eq!(d, Digester::new());
    let lanes = d.digest();
    assert_eq!(d.finish(), (lanes >> 64) as u64 ^ lanes as u64);
}

/// The 64-bit FNV prime, by which each lane multiplies.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The inverse of `odd` modulo 2^64, by Newton's iteration.
fn inverse(odd: u64) -> u64 {
    let mut x = odd;
    for _ in 0..6 {
        x = x.wrapping_mul(2u64.wrapping_sub(odd.wrapping_mul(x)));
    }
    x
}

/// The two lanes of `d`: the fold of fmix64, then that of splitmix64.
fn lanes(d: &Digester) -> (u64, u64) {
    let digest = d.digest();
    ((digest >> 64) as u64, digest as u64)
}

/// What folding a word into a lane that stood at `before` and now stands at
/// `after` xored into it: `after = (before ^ word) * prime`.
fn folded(before: u64, after: u64) -> u64 {
    after.wrapping_mul(inverse(FNV_PRIME)) ^ before
}

#[test]
fn each_word_is_mixed_by_murmur3_fmix64_in_one_lane_and_by_splitmix64_in_the_other() {
    assert_eq!(FNV_PRIME.wrapping_mul(inverse(FNV_PRIME)), 1);
    // The words: one, two and three times the golden gamma, and zero. The
    // mixed values and the digest were computed by a Python reference of
    // murmur3's fmix64 and splitmix64's finalizer (whose outputs here are
    // splitmix64's first three from the seed 0).
    let gamma = 0x9e37_79b9_7f4a_7c15_u64;
    let mixes = [
        (gamma, 0x9ca0_66f1_a4ab_2eea, 0xe220_a839_7b1d_cdaf),
        (
            gamma.wrapping_mul(2),
            0xd30b_0542_6513_3dd7,
            0x6e78_9e6a_a1b9_65f4,
        ),
        (
            gamma.wrapping_mul(3),
            0xd7f1_5155_98b6_b983,
            0x06c4_5d18_8009_454f,
        ),
        (0, 0, 0),
    ];
    let mut d = Digester::new();
    for (word, fmix, splitmix) in mixes {
        let (a, b) = lanes(&d);
        d.write_u64(word);
        let (a_after, b_after) = lanes(&d);
        assert_eq!(folded(a, a_after), fmix, "{word:#x}");
        assert_eq!(folded(b, b_after), splitmix, "{word:#x}");
    }
    assert_eq!(d.digest(), 0x4fed_02a4_512f_4c25_4adc_d3f0_a661_81ec);
}

#[test]
fn flipping_the_top_bit_of_two_words_changes_both_lanes() {
    let top = 1u64 << 63;
    for (x, y) in [(0, 0), (5, 9), (u64::MAX, 1)] {
        let plain = lanes(&{
            let mut d = Digester::new();
            d.write_u64(x);
            d.write_u64(y);
            d
        });
        let flipped = lanes(&{
            let mut d = Digester::new();
            d.write_u64(x ^ top);
            d.write_u64(y ^ top);
            d
        });
        assert_ne!(plain.0, flipped.0, "lane A, {x:#x} {y:#x}");
        assert_ne!(plain.1, flipped.1, "lane B, {x:#x} {y:#x}");
    }
}

#[test]
fn a_u128_is_its_low_word_then_its_high_word() {
    for value in [7u128 << 64, (3 << 64) | 5, u128::MAX] {
        let two = word(|d| {
            d.write_u64(value as u64);
            d.write_u64((value >> 64) as u64);
        });
        assert_eq!(word(|d| d.write_u128(value)), two, "{value:#x}");
    }
}
