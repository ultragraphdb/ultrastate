// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The walk against brute force: for small worlds drawn from a fixed seed,
//! every list of answers is enumerated on fresh copies, with no merging and
//! no copies put back. Each exploration breaks a property exactly when
//! some run does, naming a property the enumeration found broken, with a
//! list as short as the shortest that breaks it, which `replay` replays to
//! the same failure.
//!
//! A run cut off at the bound on depth is a failure of the exploration only
//! where states are left unexplored: a run that reaches the bound through
//! states merged with ones explored with more steps left leaves none. The
//! enumeration does not merge, so it cannot tell; an exploration that is
//! cut off must give a list that a run of the enumeration is cut off at,
//! no shorter than the shortest.

use crate::utils_tests::program_world::{Program, ProgramWorld};
use ultrastate_sweep::{
    explore, explore_cloned, explore_replayed, replay, Bound, Chooser, ExploreError, ExploreReport,
    Prng, Scenario, Script, Stepped, NO_CYCLE, SETTLED,
};

/// The worlds drawn.
const WORLDS: usize = 1_000;
/// The most runs enumerated for one world; a world with more is skipped.
const RUNS_MOST: usize = 20_000;

/// What breaks at the end of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Cut,
    Cycle,
    Invariant,
    Unsettled,
}

/// A quiet point: the value, and the chooser's budgets left.
type Quiet = (u64, u32, Option<u32>);

/// The enumeration of one world's runs.
struct Brute<'p> {
    program: &'p Program,
    /// Each run that failed, in the order of its list.
    broken: Vec<(Vec<u16>, Outcome)>,
    runs: usize,
}

impl Brute<'_> {
    /// The quiet point of `world`.
    fn quiet(world: &ProgramWorld) -> Quiet {
        let script = world.chooser.script().unwrap();
        (world.value, script.faults_left(), script.orders_left())
    }

    /// End the run with `list`, broken as `outcome` says.
    fn end(&mut self, list: &[u16], outcome: Option<Outcome>) {
        self.runs += 1;
        if let Some(outcome) = outcome {
            self.broken.push((list.to_vec(), outcome));
        }
    }

    /// Every run from `world`, at a quiet point after `steps` steps, which
    /// the list `list` reached passing `passed`.
    fn from(
        &mut self,
        world: &ProgramWorld,
        steps: u32,
        list: &mut Vec<u16>,
        passed: &mut Vec<Quiet>,
    ) {
        if self.runs > RUNS_MOST {
            return;
        }
        if self.program.bad == Some(world.value) {
            return self.end(list, Some(Outcome::Invariant));
        }
        if steps >= self.program.bounds.depth_max() {
            return self.end(list, Some(Outcome::Cut));
        }
        let mut answers = Vec::new();
        self.step(world, steps, list, passed, &mut answers);
    }

    /// The step from `world`, given `answers` first, then each answer to
    /// the decision it asks past them.
    fn step(
        &mut self,
        world: &ProgramWorld,
        steps: u32,
        list: &mut Vec<u16>,
        passed: &mut Vec<Quiet>,
        answers: &mut Vec<u16>,
    ) {
        let (_, faults, orders) = Self::quiet(world);
        let mut next = ProgramWorld {
            chooser: Chooser::scripted(script(answers, faults, orders)),
            value: world.value,
        };
        let stepped = self.program.step(&mut next);
        let asked = next.chooser.script().unwrap().next();
        if let Some(decision) = asked {
            for answer in 0..decision.answers() {
                answers.push(answer);
                self.step(world, steps, list, passed, answers);
                let _: Option<u16> = answers.pop();
            }
            return;
        }
        let at = list.len();
        list.extend_from_slice(answers);
        let here = Self::quiet(&next);
        let repeats = self.program.bounds.allows_repeats();
        if stepped == Stepped::Ended {
            let outcome = if self.program.bad == Some(next.value) {
                Some(Outcome::Invariant)
            } else if self.program.unsettled == Some(next.value) {
                Some(Outcome::Unsettled)
            } else {
                None
            };
            self.end(list, outcome);
        } else if !repeats && passed.contains(&here) {
            self.end(list, Some(Outcome::Cycle));
        } else {
            passed.push(here);
            self.from(&next, steps + 1, list, passed);
            let _: Option<Quiet> = passed.pop();
        }
        list.truncate(at);
    }
}

/// What an exploration of a world fails with: a property broken, or a run
/// that reached the bound on depth, with a list of answers that does so.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Failed {
    Broken(&'static str, Vec<u16>),
    Cut(Vec<u16>),
}

impl Failed {
    /// The same failure, and the length of its list.
    fn kind(&self) -> (Option<&'static str>, usize) {
        match self {
            Self::Broken(property, answers) => (Some(property), answers.len()),
            Self::Cut(answers) => (None, answers.len()),
        }
    }

    /// Whether `replay` of the list replays to the same failure.
    fn replays(&self, program: &Program) -> bool {
        match self {
            Self::Broken(property, answers) => replay(program, answers).broken().contains(property),
            Self::Cut(answers) => replay(program, answers).is_cut(),
        }
    }
}

/// The script that gives `answers` with `faults` and `orders` left.
fn script(answers: &[u16], faults: u32, orders: Option<u32>) -> Script {
    let script = Script::new(answers, faults);
    match orders {
        Some(n) => script.orders(n),
        None => script,
    }
}

/// Every failure of `program`, by brute force, each with its shortest
/// list, the first of its length; none when every run is fine. `None` when it has too many runs to
/// enumerate.
fn brute(program: &Program) -> Option<Vec<Failed>> {
    let bounds = program.bounds();
    let start = program.build(Chooser::scripted(script(
        &[],
        bounds.fault_budget(),
        bounds.order_budget(),
    )));
    let mut brute = Brute {
        program,
        broken: Vec::new(),
        runs: 0,
    };
    let mut passed = vec![Brute::quiet(&start)];
    brute.from(&start, 0, &mut Vec::new(), &mut passed);
    if brute.runs > RUNS_MOST {
        return None;
    }
    let outcomes = [
        Outcome::Cut,
        Outcome::Cycle,
        Outcome::Invariant,
        Outcome::Unsettled,
    ];
    let failures = outcomes.into_iter().filter_map(|outcome| {
        let answers = brute
            .broken
            .iter()
            .filter(|(_, o)| *o == outcome)
            .map(|(list, _)| list.clone())
            .min_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)))?;
        Some(match outcome {
            Outcome::Cut => Failed::Cut(answers),
            Outcome::Cycle => Failed::Broken(NO_CYCLE, answers),
            Outcome::Invariant => Failed::Broken(program.invariants()[0], answers),
            Outcome::Unsettled => Failed::Broken(SETTLED, answers),
        })
    });
    Some(failures.collect())
}

/// What an exploration of `program` failed with: `Ok(None)` when it did
/// not, `Err` for a failure brute force never gives.
fn failed(
    program: &Program,
    explored: Result<ExploreReport, ExploreError>,
) -> Result<Option<Failed>, ExploreError> {
    let depth = Bound::Depth(program.bounds().depth_max() as usize);
    match explored {
        Ok(_) => Ok(None),
        Err(ExploreError::Broken { property, answers }) => {
            Ok(Some(Failed::Broken(property, answers)))
        }
        Err(ExploreError::Bounded { bound, answers, .. }) if bound == depth => {
            Ok(Some(Failed::Cut(answers)))
        }
        Err(other) => Err(other),
    }
}

#[test]
fn every_exploration_agrees_with_brute_force_on_small_random_worlds() {
    let mut rng = Prng::new(0x5eed);
    let mut checked = 0;
    // The explorations, three to a world, that were fine, broke a property,
    // were cut off: each a fifth of the worlds or more.
    let mut came = [0usize; 3];
    for i in 0..WORLDS {
        let program = Program::random(&mut rng);
        let Some(failures) = brute(&program) else {
            continue;
        };
        checked += 1;
        for explored in [
            explore(&program),
            explore_cloned(&program),
            explore_replayed(&program),
        ] {
            let failure = failed(&program, explored).unwrap();
            came[match failure {
                None => 0,
                Some(Failed::Broken(..)) => 1,
                Some(Failed::Cut(_)) => 2,
            }] += 1;
            let why = format!("world {i}: {failure:?} of {failures:?}\n{program:#?}");
            let properties: Vec<_> = failures
                .iter()
                .filter(|f| matches!(f, Failed::Broken(..)))
                .map(Failed::kind)
                .collect();
            match failure {
                None => assert!(properties.is_empty(), "{why}"),
                Some(Failed::Cut(answers)) => {
                    let shortest = failures.iter().find(|f| matches!(f, Failed::Cut(_)));
                    let most = shortest.map(|f| f.kind().1);
                    assert!(most.is_some_and(|n| answers.len() >= n), "{why}");
                    assert!(Failed::Cut(answers).replays(&program), "{why}");
                }
                Some(broken) => {
                    assert!(properties.contains(&broken.kind()), "{why}");
                    assert!(broken.replays(&program), "{why}");
                }
            }
        }
        for failure in &failures {
            assert!(failure.replays(&program), "world {i}: {failure:?}");
        }
    }
    assert!(checked >= WORLDS * 9 / 10, "{checked} of {WORLDS} checked");
    assert!(
        came.iter().all(|n| *n > checked / 5),
        "{came:?} of {checked}"
    );
}
