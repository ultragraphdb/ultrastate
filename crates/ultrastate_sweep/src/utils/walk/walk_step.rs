// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer's walk), Apache-2.0.

//! One step of the walk: the world stepped, the decisions it asked
//! visited, the quiet point it reached audited.

use super::Walk;
use crate::traits::Keeper;
use crate::utils::broke::Broke;
use crate::utils::frame::Frame;
use crate::utils::walk::walk_record::edge;
use crate::utils::world_fns::{digest_of, script_of, step_caught};
use crate::{Decision, ExploreError, Kept, Scenario, Seen, Stepped};

/// The decisions a step of a world on the heap may ask without the
/// chooser's record of them allocating. A world in the arena needs no room
/// made: its allocations are the arena's.
pub(super) const ROOM: usize = 1_024;

/// Why a step could not be judged: what it did differs from before.
const NOT_SCRIPTED: &str = "its chooser is no longer scripted";
const OTHER_DECISIONS: &str = "a step given the answers it was given before asked other decisions";

impl<S: Scenario, K: Keeper<S>> Walk<'_, S, K> {
    /// Step the world from the quiet point the walk is at, giving the
    /// queued answers first. Whether there is anything left to walk.
    pub(super) fn step_once(&mut self) -> bool {
        let queue = std::mem::take(&mut self.queue);
        let expect = self.expect.take();
        let scenario = self.scenario;
        // A panic's payload is dropped where the world is kept.
        let outcome = self.keeper.with(|world| {
            let script = scenario.chooser_mut(world).script_mut()?;
            script.queue(&queue);
            if K::kept() != Kept::InArena {
                script.reserve(ROOM);
            }
            let mark = script.asked().len();
            Some((mark, step_caught(scenario, world).ok()))
        });
        self.tally.steps += 1;
        let Some((mark, stepped)) = outcome else {
            return self.nondeterministic(&queue, NOT_SCRIPTED);
        };
        let Some(script) = script_of(scenario, self.keeper.world()) else {
            return self.nondeterministic(&queue, NOT_SCRIPTED);
        };
        let given = mark + queue.len();
        let asked = script.asked();
        let same = script.departed().is_none()
            && asked.len() >= given
            && expect.is_none_or(|d| asked.get(given.wrapping_sub(1)) == Some(&d));
        if !same {
            return self.nondeterministic(&queue, OTHER_DECISIONS);
        }
        let fresh: Vec<Decision> = asked[given..].to_vec();
        for &answer in &queue {
            self.give(answer);
        }
        let Some(stepped) = stepped else {
            self.path.extend(fresh.iter().map(|_| 0));
            self.found = Some((Broke::Panicked, self.path.clone()));
            return false;
        };
        for decision in fresh {
            if !self.visit(Some(decision)) {
                self.release_cur();
                return self.backtrack();
            }
            self.push_frame(decision);
            self.give(0);
            self.parent = Some(edge(self.last, 0));
            self.tally.tried += 1;
        }
        self.after_step(stepped)
    }

    /// The world has taken a step to a new quiet point: audit it, then go
    /// on from it, or visit the run's end and go back when the step ended
    /// the run, or went on to the digest of a quiet point the run passed
    /// while the bounds allow no repeats. A step that ends the run is never
    /// a repeat.
    fn after_step(&mut self, stepped: Stepped) -> bool {
        let world = self.keeper.world();
        let at = digest_of(self.scenario, world);
        let seen = self.scenario.seen(world);
        self.steps += 1;
        self.seen = self.seen.then(seen);
        self.since.clear();
        let cycle =
            stepped == Stepped::Going && !self.bounds.allows_repeats() && self.quiets.contains(&at);
        self.quiets.push(at);
        self.quiet = at;
        self.release_cur();
        let goes_on = !cycle
            && stepped == Stepped::Going
            && self.seen.broken_bits() == 0
            && self.steps < self.bounds.depth_max();
        if !self.audit(at, goes_on) {
            return false;
        }
        if !cycle && stepped == Stepped::Going {
            return true;
        }
        if cycle {
            self.seen = self.seen.cycled();
        }
        let _: bool = self.visit(None);
        self.backtrack()
    }

    /// The run ends at the quiet point it is at, broken or cut off at the
    /// bound on depth: visit its end and go back.
    pub(super) fn stop_here(&mut self) -> bool {
        if self.seen.broken_bits() == 0 {
            self.seen = self.seen.cut_off();
        }
        let _: bool = self.visit(None);
        self.release_cur();
        self.backtrack()
    }

    /// Keep `decision`, just asked and answered 0, for its other answers:
    /// on the copy of the quiet point stepped from if there is one, else
    /// waiting on the nearest copy below it.
    fn push_frame(&mut self, decision: Decision) {
        let (snap, lead) = match self.cur {
            Some(s) => (s, false),
            None => (self.snaps.len() - 1, true),
        };
        self.snaps[snap].refs += 1;
        self.frames.push(Frame {
            snap,
            lead,
            q: self.cur_q,
            before: self.since.clone(),
            key: self.last,
            decision,
            next: 1,
        });
    }

    /// Give `answer`: it extends the list, and what is seen from here on
    /// belongs to the state after it.
    fn give(&mut self, answer: u16) {
        self.path.push(answer);
        self.since.push(answer);
        self.seen = Seen::new();
    }

    /// The step from the walk's quiet point, given `queue` first, did not
    /// run as before.
    fn nondeterministic(&mut self, queue: &[u16], reason: &str) -> bool {
        let mut answers = self.path.clone();
        answers.extend_from_slice(queue);
        self.failure = Some(ExploreError::Nondeterministic {
            answers,
            steps: self.steps + 1,
            reason: reason.to_owned(),
        });
        false
    }
}
