// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer), Apache-2.0.

//! The walk of the tree of runs on one world, going back by putting a copy
//! of it in place.
//!
//! The world's chooser answers a decision past its list 0 at once and
//! records it; once the step is over, the walk visits each decision so
//! recorded, and keeps those with answers left as frames. To try another
//! answer, the world at the quiet point before the step is put back and
//! that one step is run again, the answers it gave before the decision
//! given again, then the next answer.
//!
//! Most quiet points have no decision with answers left after them, so a
//! quiet point is not copied when it is reached. A decision with answers
//! left waits on the nearest copy below it; when the walk first comes back
//! to it, that copy is put back and the steps from there are run again,
//! answering as the walk did, which copies its quiet point and those of
//! the other decisions waiting on the same copy on the way. Each step the
//! walk took is run again at most once for this.
//!
//! States are merged by key ([`state_key`](crate::utils::world_fns::state_key)),
//! unless the state merged with had fewer steps left before the bound on
//! depth. The first time a second list of answers reaches a quiet point's
//! digest, the first list is replayed on a fresh world and the two worlds
//! are compared whole ([`Scenario::same`]).

mod walk_back;
mod walk_step;
mod walk_visit;

use crate::traits::Keeper;
use crate::utils::broke::Broke;
use crate::utils::first::First;
use crate::utils::frame::Frame;
use crate::utils::pos::Pos;
use crate::utils::shortest::shortest;
use crate::utils::snap::Snap;
use crate::utils::tally::Tally;
use crate::utils::world_fns::{digest_of, misbuilt};
use crate::{Bound, Bounds, Decision, ExploreError, ExploreReport, Scenario, Seen, SEEN_MOST};
use std::collections::HashMap;
use std::time::Instant;

/// Explore `scenario` on one world that `K` keeps.
pub(crate) fn walk<S: Scenario, K: Keeper<S>>(scenario: &S) -> Result<ExploreReport, ExploreError> {
    let keeper = K::build(scenario)?;
    let mut walk = Walk::new(scenario, keeper);
    walk.run();
    walk.finish()
}

/// The walk of one exploration.
pub(crate) struct Walk<'s, S: Scenario, K: Keeper<S>> {
    scenario: &'s S,
    bounds: Bounds,
    keeper: K,
    /// Each state visited, by key, with the steps it had left.
    visited: HashMap<u128, u32>,
    /// The first list to reach each quiet point's digest.
    firsts: HashMap<u128, First>,
    tally: Tally,
    /// The cases reached, one bit each.
    reached: u16,
    found: Option<(Broke, Vec<u16>)>,
    failure: Option<ExploreError>,
    stop: Option<Bound>,
    frames: Vec<Frame>,
    snaps: Vec<Snap<K::Copy>>,
    pool: Vec<K::Copy>,
    /// The copy just put back, which the next step starts from.
    resumed: Option<usize>,
    /// The copy of the quiet point the walk is stepping from, if it has
    /// one, and where the walk stood there.
    cur: Option<usize>,
    cur_q: Pos,
    /// The answers the next step gives first, and the decision its last
    /// one answers.
    queue: Vec<u16>,
    expect: Option<Decision>,
    quiet: u128,
    quiets: Vec<u128>,
    since: Vec<u16>,
    path: Vec<u16>,
    seen: Seen,
    steps: u32,
    start: Instant,
}

impl<'s, S: Scenario, K: Keeper<S>> Walk<'s, S, K> {
    fn new(scenario: &'s S, keeper: K) -> Self {
        Self {
            scenario,
            bounds: scenario.bounds(),
            keeper,
            visited: HashMap::new(),
            firsts: HashMap::new(),
            tally: Tally::default(),
            reached: 0,
            found: None,
            failure: None,
            stop: None,
            frames: Vec::new(),
            snaps: Vec::new(),
            pool: Vec::new(),
            resumed: None,
            cur: None,
            cur_q: Pos::default(),
            queue: Vec::new(),
            expect: None,
            quiet: 0,
            quiets: Vec::new(),
            since: Vec::new(),
            path: Vec::new(),
            seen: Seen::new(),
            steps: 0,
            start: Instant::now(),
        }
    }

    /// Walk the tree from the world's start until every answer is tried, a
    /// failure is found, or a bound is reached.
    fn run(&mut self) {
        if !self.start_world() {
            return;
        }
        loop {
            self.cur_q = self.pos();
            self.cur = self.resumed.take();
            let go_on = if self.seen.broken_bits() != 0 || self.steps >= self.bounds.depth_max() {
                self.stop_here()
            } else if self.start.elapsed() > self.bounds.time_limit() {
                self.stop = Some(Bound::Time(self.bounds.time_limit()));
                false
            } else {
                self.step_once()
            };
            if !go_on {
                return;
            }
        }
    }

    /// The world just built: its quiet point, the first copy, below every
    /// other and never dropped. False when it is misbuilt.
    fn start_world(&mut self) -> bool {
        let world = self.keeper.world();
        if let Some(reason) = misbuilt(self.scenario, world) {
            self.failure = Some(ExploreError::Misbuilt { reason });
            return false;
        }
        self.quiet = digest_of(self.scenario, world);
        self.seen = self.scenario.seen(world);
        self.quiets.push(self.quiet);
        let first = First {
            prefix: Vec::new(),
            steps: 0,
            audited: false,
        };
        let _: Option<First> = self.firsts.insert(self.quiet, first);
        let root = self.take_snap(self.pos());
        self.snaps[root].refs = 1;
        self.resumed = Some(root);
        true
    }

    /// Whether the walk goes on: nothing found, nothing failed, no bound
    /// reached.
    const fn going(&self) -> bool {
        self.found.is_none() && self.failure.is_none() && self.stop.is_none()
    }

    /// What the walk came to.
    fn finish(self) -> Result<ExploreReport, ExploreError> {
        let elapsed = self.start.elapsed();
        let report = ExploreReport::new(self.tally, elapsed, self.bounds, K::in_arena());
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        if let Some((broke, found)) = self.found {
            let answers = shortest(self.scenario, broke, found);
            return Err(match broke.name(self.scenario) {
                Some(property) => ExploreError::Broken { property, answers },
                None => ExploreError::Bounded {
                    bound: Bound::Depth(self.bounds.depth_max() as usize),
                    answers,
                    report: Box::new(report),
                },
            });
        }
        if let Some(bound) = self.stop {
            return Err(ExploreError::Bounded {
                bound,
                answers: self.path,
                report: Box::new(report),
            });
        }
        let reached = self.reached;
        let missed = self
            .scenario
            .cases()
            .iter()
            .enumerate()
            .find(|(i, _)| *i >= SEEN_MOST || reached & (1 << i) == 0);
        match missed {
            Some((_, case)) => Err(ExploreError::NeverReached { case }),
            None => Ok(report),
        }
    }

    /// Where the walk stands.
    const fn pos(&self) -> Pos {
        Pos {
            path: self.path.len(),
            quiets: self.quiets.len(),
            quiet: self.quiet,
            seen: self.seen,
            steps: self.steps,
        }
    }
}
