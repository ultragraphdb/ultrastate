// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A seed fixes the sequence.

use ultrastate_sweep::Prng;

#[test]
fn a_seed_fixes_the_sequence() {
    let draws = |seed| {
        let mut rng = Prng::new(seed);
        (0..64).map(|_| rng.next_u64()).collect::<Vec<_>>()
    };
    assert_eq!(draws(3), draws(3));
    assert_ne!(draws(3), draws(4));
    // xoshiro256** seeded by splitmix64 from 0 and from 0x5eed: its first
    // outputs, the same on every platform.
    let from_zero = [
        0x99ec_5f36_cb75_f2b4,
        0xbf6e_1f78_4956_452a,
        0x1a5f_849d_4933_e6e0,
        0x6aa5_94f1_262d_2d2c,
        0xbba5_ad4a_1f84_2e59,
        0xffef_8375_d9eb_caca,
    ];
    assert_eq!(draws(0)[..6], from_zero);
    let from_seed = [
        0xef33_f170_5524_4b74,
        0xe1f5_9111_2fb5_051b,
        0xd8ab_0564_0214_863a,
    ];
    assert_eq!(draws(0x5eed)[..3], from_seed);
}

#[test]
fn draws_stay_in_range_and_a_zero_chance_never_fires() {
    let mut rng = Prng::new(11);
    for n in 1..200 {
        assert!(rng.below(n) < n);
    }
    assert!((0..1_000).all(|_| !rng.chance(0)));
    assert!((0..1_000).all(|_| rng.chance(1_000_000)));
    let fired = (0..10_000).filter(|_| rng.chance(500_000)).count();
    assert!((4_000..6_000).contains(&fired), "{fired}");
}

#[test]
fn a_chance_fires_when_the_draw_lies_below_it() {
    for seed in 1..20 {
        let draw = Prng::new(seed).below(1_000_000) as u32;
        assert!(draw > 0, "seed {seed}");
        assert!(!Prng::new(seed).chance(draw), "seed {seed}: {draw}");
        assert!(Prng::new(seed).chance(draw + 1), "seed {seed}: {draw}");
    }
}
