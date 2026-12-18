// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer's walk), Apache-2.0.

//! Going back in the tree: copies taken, put back and dropped, and quiet
//! points without a copy brought back by running steps again.

use super::Walk;
use crate::traits::Keeper;
use crate::utils::pos::Pos;
use crate::utils::snap::Snap;
use crate::utils::walk::walk_record::edge;
use crate::utils::walk::walk_step::ROOM;
use crate::utils::world_fns::{digest_of, script_of, step_caught};
use crate::{ExploreError, Kept, Scenario};

impl<S: Scenario, K: Keeper<S>> Walk<'_, S, K> {
    /// Go to the next answer of the deepest decision with one left: put
    /// its quiet point back, and queue the answers its step gave before it
    /// and the next. False when every answer has been tried, or the walk
    /// stops.
    ///
    /// Each copy is dropped once no decision needs it, after the step from
    /// it ([`release_cur`](Self::release_cur)), so the top frame's copy is
    /// the top one here.
    pub(super) fn backtrack(&mut self) -> bool {
        if !self.going() {
            return false;
        }
        let Some(lead) = self.frames.last().map(|f| f.lead) else {
            return false;
        };
        if lead && !self.bring_back() {
            return false;
        }
        let top = self.frames.len() - 1;
        let frame = &mut self.frames[top];
        let answer = frame.next;
        frame.next += 1;
        let snap = frame.snap;
        self.queue.clear();
        self.queue.extend_from_slice(&frame.before);
        self.queue.push(answer);
        self.expect = Some(frame.decision);
        self.parent = Some(edge(frame.key, answer));
        if frame.next == frame.decision.answers() {
            let _: Option<_> = self.frames.pop();
            self.snaps[snap].refs -= 1;
        }
        debug_assert_eq!(
            self.snaps.len(),
            snap + 1,
            "a copy above the deepest frame's"
        );
        if !lead && !self.put_back(snap) {
            return false;
        }
        // Where `bring_back` ran, the world stands at the copy it just took.
        self.place(self.snaps[snap].pos);
        self.resumed = Some(snap);
        self.tally.tried += 1;
        true
    }

    /// Copy the quiet points of the top frame and of every frame below it
    /// that waits on the same copy: put that copy back and run the steps
    /// from it again, answering as the walk did, copying each quiet point
    /// on the way. False when a step does not run as before.
    fn bring_back(&mut self) -> bool {
        let anchor = self.frames[self.frames.len() - 1].snap;
        let mut targets: Vec<Pos> = Vec::new();
        for f in self.frames.iter().filter(|f| f.lead && f.snap == anchor) {
            if targets.last().is_none_or(|p| p.steps != f.q.steps) {
                targets.push(f.q);
            }
        }
        debug_assert_eq!(
            self.snaps.len(),
            anchor + 1,
            "a copy above the deepest frame's"
        );
        if !self.put_back(anchor) {
            return false;
        }
        let mut from = self.snaps[anchor].pos;
        for q in targets {
            if !self.run_again(from, q) {
                return false;
            }
            let s = self.take_snap(q);
            for f in self.frames.iter_mut() {
                if f.lead && f.snap == anchor && f.q.steps == q.steps {
                    f.snap = s;
                    f.lead = false;
                    self.snaps[s].refs += 1;
                    self.snaps[anchor].refs -= 1;
                }
            }
            from = q;
        }
        true
    }

    /// Run the world, standing at `from`, to `to` again, giving the
    /// answers the walk gave between them. False, with the failure, when
    /// it does not get there as before.
    fn run_again(&mut self, from: Pos, to: Pos) -> bool {
        let scenario = self.scenario;
        let answers = &self.path[from.path..to.path];
        // A chooser no longer scripted takes no answers, and fails the
        // check of the answers used below.
        let ran = self.keeper.with(|world| {
            if let Some(script) = scenario.chooser_mut(world).script_mut() {
                script.queue(answers);
            }
            (from.steps..to.steps).all(|_| {
                if K::kept() != Kept::InArena {
                    if let Some(script) = scenario.chooser_mut(world).script_mut() {
                        script.reserve(ROOM);
                    }
                }
                step_caught(scenario, world).is_ok()
            })
        });
        self.tally.rerun += (to.steps - from.steps) as usize;
        let world = self.keeper.world();
        let arrived = ran
            && script_of(scenario, world)
                .is_some_and(|s| s.used() == to.path && s.departed().is_none())
            && digest_of(scenario, world) == to.quiet;
        if !arrived {
            self.failure = Some(ExploreError::Nondeterministic {
                answers: self.path[..to.path].to_vec(),
                steps: to.steps,
                reason: "the steps to a quiet point, run again, did not reach it".to_owned(),
            });
        }
        arrived
    }

    /// Put the copy `snap` in place of the world. False, with the failure,
    /// when the world cannot be brought back to it.
    pub(super) fn put_back(&mut self, snap: usize) -> bool {
        let copy = &self.snaps[snap];
        match self.keeper.put(self.scenario, &copy.copy) {
            Ok(()) => true,
            Err(reason) => {
                self.failure = Some(ExploreError::Nondeterministic {
                    answers: self.path[..copy.pos.path].to_vec(),
                    steps: copy.pos.steps,
                    reason,
                });
                false
            }
        }
    }

    /// Copy the world, which stands at `pos`.
    pub(super) fn take_snap(&mut self, pos: Pos) -> usize {
        let answers = &self.path[..pos.path];
        let copy = self
            .keeper
            .take(self.scenario, self.pool.pop(), answers, pos.steps);
        self.tally.copies += 1;
        self.snaps.push(Snap { copy, pos, refs: 0 });
        self.snaps.len() - 1
    }

    /// Drop the copies on top, down to `snap`, that no decision needs any
    /// more.
    fn release(&mut self, snap: usize) {
        while self.snaps.len() > snap {
            let Some(s) = self.snaps.pop_if(|s| s.refs == 0) else {
                return;
            };
            self.pool.push(s.copy);
        }
    }

    /// Drop the copy of the quiet point just stepped from, if no decision
    /// needs it any more.
    pub(super) fn release_cur(&mut self) {
        if let Some(s) = self.cur.take() {
            self.release(s);
        }
    }

    /// Set the walk to where it stood at `pos`, on the path it is on.
    fn place(&mut self, pos: Pos) {
        self.path.truncate(pos.path);
        self.quiets.truncate(pos.quiets);
        self.quiet = pos.quiet;
        self.seen = pos.seen;
        self.steps = pos.steps;
        self.since.clear();
    }
}
