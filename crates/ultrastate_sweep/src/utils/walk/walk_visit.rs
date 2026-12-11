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
use crate::utils::replay::replay_to;
use crate::utils::world_fns::{digest_of, state_key};
use crate::{Bound, Decision, ExploreError, Scenario};

impl<S: Scenario, K: Keeper<S>> Walk<'_, S, K> {
    /// Visit the state the walk is at, which asks `next` or ends the run:
    /// whether to go on from it. Not when it merges with a state visited
    /// with as many steps left, when it breaks a property, or when it is
    /// one state more than the bound allows.
    pub(super) fn visit(&mut self, next: Option<Decision>) -> bool {
        let key = state_key(self.quiet, &self.since, next, self.seen);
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

    /// The walk has reached the quiet point whose digest is `at`. The first
    /// list to reach a digest is kept; the first other list to reach it is
    /// audited: the first list is replayed on a fresh world, which must
    /// reach the same digest and be the same as this one, compared whole.
    /// Whether the audit, if there was one, passed.
    pub(super) fn audit(&mut self, at: u128) -> bool {
        let (prefix, steps) = match self.firsts.get_mut(&at) {
            None => {
                let first = First {
                    prefix: self.path.clone(),
                    steps: self.steps,
                    audited: false,
                };
                let _: Option<First> = self.firsts.insert(at, first);
                return true;
            }
            Some(first) if first.audited => return true,
            Some(first) => {
                first.audited = true;
                (first.prefix.clone(), first.steps)
            }
        };
        self.tally.audits += 1;
        let failure = match replay_to(self.scenario, &prefix, steps) {
            Err(reason) => Some(ExploreError::Nondeterministic {
                answers: prefix,
                steps,
                reason,
            }),
            Ok(world) => {
                let digest = digest_of(self.scenario, &world);
                if digest != at {
                    Some(ExploreError::Nondeterministic {
                        answers: prefix,
                        steps,
                        reason: format!("it reached the digest {digest:#x}, not {at:#x}"),
                    })
                } else if !self.scenario.same(&world, self.keeper.world()) {
                    Some(ExploreError::Collision {
                        digest: at,
                        first: prefix,
                        second: self.path.clone(),
                    })
                } else {
                    None
                }
            }
        };
        self.failure = failure;
        self.failure.is_none()
    }
}
