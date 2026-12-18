// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer's visits and merge audit), Apache-2.0.

//! A state visited, merged or judged; a quiet point's first merge
//! audited.

use super::Walk;
use crate::traits::Keeper;
use crate::utils::broke::Broke;
use crate::utils::first::First;
use crate::utils::follow::follow;
use crate::utils::replay::replay_to;
use crate::utils::world_fns::{digest_of, state_key};
use crate::{Bound, Decision, ExploreError, Scenario};

impl<S: Scenario, K: Keeper<S>> Walk<'_, S, K> {
    /// Visit the state the walk is at, which asks `next` or ends the run:
    /// whether to go on from it. Not when it merges with a state visited
    /// with as many steps left, when it breaks a property, or when it is
    /// one state more than the bound allows. The state is recorded as what
    /// the answer last given led to.
    pub(super) fn visit(&mut self, next: Option<Decision>) -> bool {
        let key = state_key(self.quiet, &self.since, next, self.seen);
        if let (Some(from), Some(record)) = (self.parent.take(), self.record.as_mut()) {
            let _: Option<u64> = record.insert(from, key as u64);
        }
        self.last = key;
        if let Some(first) = self.firsts.get_mut(&self.quiet) {
            first.visited = true;
        }
        let left = self.bounds.depth_max().saturating_sub(self.steps);
        match self.visited.get_mut(&key) {
            Some(had) if *had >= left => return false,
            Some(had) => *had = left,
            None => {
                if self.tally.states >= self.bounds.states_max() {
                    self.stop = Some(Bound::States(self.bounds.states_max()));
                    return false;
                }
                let _: Option<u32> = self.visited.insert(key, left);
                self.tally.states += 1;
            }
        }
        self.tally.answers = self.tally.answers.max(self.path.len());
        self.tally.depth = self.tally.depth.max(self.steps as usize);
        if let Some(decision) = next {
            self.tally.events += usize::from(decision.answers());
        }
        self.reached |= self.seen.reached_bits();
        match Broke::of(self.seen, next.is_some()) {
            Some(broke) => {
                self.found = Some((broke, self.path.clone()));
                false
            }
            None => true,
        }
    }

    /// The walk has reached the quiet point whose digest is `at`, and goes
    /// on from it when `goes_on`. The first list to reach a digest is
    /// kept; the first other list to reach it is audited. Whether the
    /// audit, if there was one, passed.
    ///
    /// Once worlds are known to be compared by behaviour, a list is
    /// audited only where it can merge and be told apart: where the walk
    /// goes on, from a quiet point some state was visited from. It passes
    /// when it follows the walk's record; else both lists are replayed.
    pub(super) fn audit(&mut self, at: u128, goes_on: bool) -> bool {
        let by_behaviour = self.by_behaviour == Some(true);
        let Some(first) = self.firsts.get_mut(&at) else {
            let first = First {
                prefix: self.path.clone(),
                steps: self.steps,
                audited: false,
                visited: false,
            };
            let _: Option<First> = self.firsts.insert(at, first);
            return true;
        };
        if first.audited || (by_behaviour && !(goes_on && first.visited)) {
            return true;
        }
        first.audited = true;
        self.tally.audits += 1;
        if by_behaviour && self.follows_record() {
            self.tally.recorded += 1;
            return true;
        }
        if self.failure.is_none() {
            self.failure = self.replayed(at);
        }
        self.failure.is_none()
    }

    /// Audit the first merge at `at` on a fresh world: the first list to
    /// reach the digest is replayed, must reach the same digest, and its
    /// world must be the same as the walk's, compared whole, or do the
    /// same next where the two cannot be compared. How the audit failed,
    /// if it did.
    fn replayed(&mut self, at: u128) -> Option<ExploreError> {
        let (first, steps) = self.firsts.get(&at).map(|f| (f.prefix.clone(), f.steps))?;
        let world = match replay_to(self.scenario, &first, steps) {
            Ok(world) => world,
            Err(reason) => {
                return Some(ExploreError::Nondeterministic {
                    answers: first,
                    steps,
                    reason,
                })
            }
        };
        let digest = digest_of(self.scenario, &world);
        if digest != at {
            return Some(ExploreError::Nondeterministic {
                answers: first,
                steps,
                reason: format!("it reached the digest {digest:#x}, not {at:#x}"),
            });
        }
        let same = self.scenario.same(&world, self.keeper.world());
        self.by_behaviour = Some(same.is_none());
        match same {
            Some(same) => {
                // Worlds compared whole need no record.
                self.record = None;
                (!same).then(|| ExploreError::Collision {
                    digest: at,
                    first,
                    second: self.path.clone(),
                })
            }
            None => self.by_behaviour(at, first),
        }
    }

    /// Audit the first merge at `at` of `first` with the walk's list by
    /// behaviour: follow both on alike in each audit run, and fail when
    /// they part.
    fn by_behaviour(&self, at: u128, first: Vec<u16>) -> Option<ExploreError> {
        let (runs, steps) = (self.bounds.audit_runs(), self.bounds.audit_steps());
        for run in 0..runs {
            // The first run answers 0 throughout; the others are seeded.
            let seed = (run > 0).then_some(u64::from(run));
            let a = follow(self.scenario, &first, seed, steps);
            let b = follow(self.scenario, &self.path, seed, steps);
            if a != b {
                let (pa, pb) = (&a.1, &b.1);
                let parted = pa.iter().zip(pb).position(|(x, y)| x != y);
                return Some(ExploreError::Diverged {
                    digest: at,
                    first,
                    second: self.path.clone(),
                    seed,
                    at: parted.unwrap_or(pa.len().min(pb.len())),
                });
            }
        }
        None
    }
}
