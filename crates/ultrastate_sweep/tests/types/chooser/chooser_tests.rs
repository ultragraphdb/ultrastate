// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser's and the digest's tests
// of `longshore_common`), Apache-2.0.

//! A chooser seeded draws from its sequence; in a digest and compared, it
//! counts what decides its later answers and leaves out how it got there.

use ultrastate_sweep::{Chooser, Digest, Digester, Fault, Kind, Prng, Script};

const RESET: Fault = Fault::new("reset");

fn digest(chooser: &Chooser) -> u128 {
    let mut d = Digester::new();
    chooser.digest(&mut d);
    d.digest()
}

#[test]
fn seeded_draws_from_its_sequence() {
    for seed in [0, 1, 7, 0x5eed] {
        let (mut chooser, mut rng) = (Chooser::seeded(seed), Prng::new(seed));
        for i in 0..2_000u64 {
            let rate = (i % 5) as u32 * 250_000;
            assert_eq!(chooser.chance(RESET, rate), rng.chance(rate));
            let n = 1 + i % 9;
            assert_eq!(chooser.below(Kind::Size, n), rng.below(n));
            assert_eq!(chooser.below(Kind::Pick, n), rng.below(n));
        }
        assert!(chooser.script().is_none());
    }
}

#[test]
fn a_scripts_place_in_its_list_does_not_count_but_its_budget_does() {
    let mut a = Chooser::scripted(Script::new(&[0, 0], 2));
    let b = Chooser::scripted(Script::new(&[], 2));
    let _: u64 = a.below(Kind::Pick, 3);
    let _: bool = a.chance(RESET, 10);
    assert_eq!(digest(&a), digest(&b), "the answers given do not count");
    assert!(a.same(&b));
    let _: bool = a.chance(RESET, 10);
    let mut fired = Chooser::scripted(Script::new(&[1], 2));
    let _: bool = fired.chance(RESET, 10);
    assert_ne!(digest(&fired), digest(&b), "a fault spent counts");
    assert!(!fired.same(&b));
    let ordered = Chooser::scripted(Script::new(&[], 2).orders(1));
    assert_ne!(digest(&ordered), digest(&b));
    let usual = Chooser::scripted(Script::new(&[], 2).usual(Kind::Odds));
    assert!(!usual.same(&b));
}

#[test]
fn a_seeded_choosers_place_in_its_sequence_counts() {
    let (mut a, b) = (Chooser::seeded(5), Chooser::seeded(5));
    assert_eq!(digest(&a), digest(&b));
    assert!(a.same(&b));
    let _: u64 = a.below(Kind::Pick, 9);
    assert_ne!(digest(&a), digest(&b));
    assert!(!a.same(&b));
    assert_ne!(digest(&Chooser::seeded(6)), digest(&b));
    let scripted = Chooser::scripted(Script::new(&[], 0));
    assert!(!b.same(&scripted) && !scripted.same(&b));
    assert_ne!(digest(&scripted), digest(&b));
}
