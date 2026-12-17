// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One layer of the exploration as Longshore's explorer runs it.

use super::{Layer, Machine, Root, Rule};
use longshore_common::sim::choose::{Chooser, Kind, Script};
use longshore_common::sim::digest::{Digest, Digester};
use longshore_explore::{Bounds, Scenario, Seen, Stepped};
use std::sync::Arc;

/// From each of `roots`, every run of the machine to its next root.
#[derive(Clone)]
pub struct MachineScenario {
    pub layer: Arc<Layer>,
    pub roots: Arc<[Root]>,
    pub bounds: Bounds,
}

impl MachineScenario {
    /// The root that `answers` begin at, and the moves they make from it.
    pub fn story(&self, answers: &[u16]) -> Vec<String> {
        let chooser = Chooser::scripted(Script::new(answers, 0));
        let mut run = Run::Choosing(chooser, true);
        loop {
            let _more: Stepped = self.step(&mut run);
            let seen = self.seen(&run);
            if seen.is_settled() || seen.broken_bits() != 0 {
                break;
            }
        }
        match run {
            Run::Choosing(..) => Vec::new(),
            Run::Going(root, machine) => {
                let first = format!("{root:?}");
                std::iter::once(first)
                    .chain(machine.story().iter().cloned())
                    .collect()
            }
        }
    }
}

/// A run picks its root, and then goes on from there.
pub enum Run {
    /// Not yet; and whether to write down the moves.
    Choosing(Chooser, bool),
    Going(Root, Box<Machine>),
}

impl Scenario for MachineScenario {
    type Run = Run;

    fn build(&self, chooser: Chooser) -> Run {
        Run::Choosing(chooser, false)
    }

    fn chooser<'r>(&self, run: &'r Run) -> &'r Chooser {
        match run {
            Run::Choosing(chooser, _) => chooser,
            Run::Going(_, machine) => machine.chooser(),
        }
    }

    fn step(&self, run: &mut Run) -> Stepped {
        match run {
            Run::Choosing(chooser, tell) => {
                let pick = chooser.below(Kind::Act, self.roots.len() as u64);
                let root = self.roots[usize::try_from(pick).unwrap()].clone();
                let machine = Machine::at(&root, &self.layer, chooser.clone(), *tell);
                *run = Run::Going(root, Box::new(machine));
                Stepped::Going
            }
            Run::Going(_, machine) => {
                machine.step(&self.layer);
                if machine.is_over() {
                    Stepped::Ended
                } else {
                    Stepped::Going
                }
            }
        }
    }

    fn digest(&self, run: &Run, d: &mut Digester) {
        if let Run::Going(_, machine) = run {
            machine.digest(d);
        }
    }

    fn seen(&self, run: &Run) -> Seen {
        match run {
            Run::Choosing(..) => Seen::new(),
            Run::Going(_, machine) => {
                let seen = Seen::new().settled(machine.is_over());
                match machine.broken() {
                    Some(rule) => seen.broken(rule.index()),
                    None => seen,
                }
            }
        }
    }

    fn invariants(&self) -> &'static [&'static str] {
        Rule::TEXTS
    }

    fn cases(&self) -> &'static [&'static str] {
        &[]
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// Runs are short, and notes from them must outlive them: each state is replayed, on every core.
    fn in_arena(&self) -> bool {
        false
    }
}
