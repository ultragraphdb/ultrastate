// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world that allocates as it steps: a ledger of accounts in a map, and a
//! log of every deposit, which only records history and is left out of the
//! digest.

use std::collections::BTreeMap;
use ultrastate_sweep::{
    Bounds, Chooser, Digest, Digester, KeptInArena, Kind, Scenario, Seen, Stepped,
};

/// A ledger of `rounds` deposits into one of three accounts.
#[derive(Clone, Copy, Debug)]
pub struct Ledger {
    pub rounds: u32,
    /// A deliberate bug: a deposit into an account that holds money already
    /// is credited twice.
    pub credits_twice: bool,
}

/// The ledger's world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Books {
    pub chooser: Chooser,
    pub round: u32,
    pub balances: BTreeMap<String, u64>,
    /// Every deposit, in order: history only.
    pub log: Vec<(String, u64)>,
}

impl Scenario for Ledger {
    type World = Books;

    fn build(&self, chooser: Chooser) -> Books {
        Books {
            chooser,
            round: 0,
            balances: BTreeMap::new(),
            log: Vec::new(),
        }
    }

    fn chooser<'w>(&self, world: &'w Books) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut Books) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut Books) -> Stepped {
        let account = format!("account-{}", world.chooser.below(Kind::Pick, 3));
        let amount = 1 + world.chooser.below(Kind::Size, 10);
        let held = world.balances.entry(account.clone()).or_insert(0);
        let twice = self.credits_twice && *held > 0;
        *held += if twice { 2 * amount } else { amount };
        world.log.push((account, amount));
        world.round += 1;
        if world.round == self.rounds {
            Stepped::Ended
        } else {
            Stepped::Going
        }
    }

    fn digest(&self, world: &Books, d: &mut Digester) {
        d.add(&world.round);
        d.add(&world.balances);
        world.chooser.digest(d);
    }

    fn same(&self, a: &Books, b: &Books) -> Option<bool> {
        Some((a.round, &a.balances) == (b.round, &b.balances) && a.chooser.same(&b.chooser))
    }

    fn seen(&self, world: &Books) -> Seen {
        let logged: u64 = world.log.iter().map(|(_, amount)| amount).sum();
        let held: u64 = world.balances.values().sum();
        let mut seen = Seen::new().settled(true);
        if logged != held || world.log.len() != world.round as usize {
            seen = seen.broken(0);
        }
        seen
    }

    fn invariants(&self) -> &'static [&'static str] {
        &["the balances hold what the log deposited"]
    }

    fn bounds(&self) -> Bounds {
        Bounds::new()
    }
}

// SAFETY: the map, the log and their strings are all allocated by the
// build and the steps; the steps print nothing and touch nothing outside
// the world.
unsafe impl KeptInArena for Ledger {}
