// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer's check of a merge against the walk's record), Apache-2.0.

//! A merge audited against the walk's record: the list that merged is
//! followed on from a copy of the walk's world, and each state it reaches
//! must be the one the walk recorded for the same answer.

use super::Walk;
use crate::traits::Keeper;
use crate::utils::pos::Pos;
use crate::utils::seeded::follow_on;
use crate::utils::walk::walk_step::ROOM;
use crate::utils::world_fns::{digest_of, script_of, state_key, step_caught};
use crate::{Digester, Kept, Scenario, Seen, Stepped};

/// The record's key of the answer `answer` given at the state `key`.
pub(super) fn edge(key: u128, answer: u16) -> u64 {
    let mut d = Digester::new();
    d.add(&key);
    d.add(&answer);
    d.digest() as u64
}

/// Where a list followed on stands: the last quiet point's digest, what
/// was seen since the last answer, the steps taken, and the answer last
/// given, as the record's key.
struct Followed {
    quiet: u128,
    seen: Seen,
    steps: u32,
    from: Option<u64>,
}

impl<S: Scenario, K: Keeper<S>> Walk<'_, S, K> {
    /// Whether the walk's list, followed on from the quiet point the world
    /// is at in each audit run, reaches only states the walk recorded for
    /// the answers it gives: the first run answers 0 to every decision,
    /// each other from a seed of its own, as the audit on fresh worlds
    /// does. The world is put back as it was. False, with the failure,
    /// when it cannot be.
    ///
    /// The walk went on with every answer from each state it visited, so a
    /// list that merges soundly reaches the states recorded. False also
    /// where the record has no state for an answer.
    pub(super) fn follows_record(&mut self) -> bool {
        let pos = self.pos();
        let copy = self.take_snap(pos);
        let mut follows = true;
        for run in 0..self.bounds.audit_runs() {
            follows = (run == 0 || self.put_back(copy)) && self.run_follows(run, pos);
            if !follows {
                break;
            }
        }
        let back = self.failure.is_none() && self.put_back(copy);
        if let Some(snap) = self.snaps.pop() {
            self.pool.push(snap.copy);
        }
        follows && back
    }

    /// Whether the world, at the quiet point `pos`, reaches only recorded
    /// states in the audit run `run`: until it has passed as many quiet
    /// points as an audit run follows, or stops where the walk would.
    fn run_follows(&mut self, run: u32, pos: Pos) -> bool {
        let mut at = Followed {
            quiet: pos.quiet,
            seen: pos.seen,
            steps: pos.steps,
            from: None,
        };
        follow_on((run > 0).then_some(u64::from(run)));
        let mut follows = true;
        for _ in 0..self.bounds.audit_steps() {
            // `None` where the run stopped at a state, recorded or not.
            let Some(going) = self.step_follows(&mut at) else {
                break;
            };
            follows = going;
            if !follows {
                break;
            }
        }
        follow_on(None);
        self.quiets.truncate(pos.quiets);
        follows
    }

    /// One step of a list followed on from `at`: whether each state it
    /// came to is the one recorded, and `None` once the run has stopped as
    /// the walk's would, at a recorded state. False also when the step did
    /// not run to its end.
    fn step_follows(&mut self, at: &mut Followed) -> Option<bool> {
        let scenario = self.scenario;
        if at.seen.broken_bits() != 0 || at.steps >= self.bounds.depth_max() {
            if at.seen.broken_bits() == 0 {
                at.seen = at.seen.cut_off();
            }
            return self.ends_recorded(at);
        }
        let stepped = self.keeper.with(|world| {
            let script = scenario.chooser_mut(world).script_mut()?;
            if K::kept() != Kept::InArena {
                script.reserve(ROOM);
            }
            let mark = script.asked().len();
            step_caught(scenario, world).ok().map(|s| (mark, s))
        });
        let world = self.keeper.world();
        let (Some((mark, stepped)), Some(script)) = (stepped, script_of(scenario, world)) else {
            return Some(false);
        };
        let mut since: Vec<u16> = Vec::new();
        for (decision, answer) in script.asked()[mark..].iter().zip(&script.given()[mark..]) {
            let key = state_key(at.quiet, &since, Some(*decision), at.seen);
            if !self.is_recorded(at.from, key) {
                return Some(false);
            }
            since.push(*answer);
            at.seen = Seen::new();
            at.from = Some(edge(key, *answer));
        }
        at.quiet = digest_of(scenario, world);
        at.seen = at.seen.then(scenario.seen(world));
        at.steps += 1;
        let cycle = stepped == Stepped::Going
            && !self.bounds.allows_repeats()
            && self.quiets.contains(&at.quiet);
        self.quiets.push(at.quiet);
        if cycle {
            at.seen = at.seen.cycled();
        }
        if cycle || stepped == Stepped::Ended {
            return self.ends_recorded(at);
        }
        Some(true)
    }

    /// The run followed on stops at `at`: `None` when its end is the state
    /// recorded, false when it is not.
    fn ends_recorded(&self, at: &Followed) -> Option<bool> {
        let key = state_key(at.quiet, &[], None, at.seen);
        (!self.is_recorded(at.from, key)).then_some(false)
    }

    /// Whether the state `key` is the one recorded for the answer `from`.
    /// The state a list is followed on from was reached by no answer of
    /// the run, and is taken as it is.
    fn is_recorded(&self, from: Option<u64>, key: u128) -> bool {
        from.is_none_or(|from| {
            let recorded = self.record.as_ref().and_then(|record| record.get(&from));
            recorded == Some(&(key as u64))
        })
    }
}
