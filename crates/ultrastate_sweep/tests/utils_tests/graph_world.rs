// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A world that walks a graph given as a table: at each node, a step asks
//! which successor to go to, goes on to its one successor without asking,
//! or ends the run. Small enough to count by hand, and shaped to reach a
//! node by lists of answers of other lengths and other numbers of steps.

use ultrastate_sweep::{
    Bounds, Chooser, Digest, Digester, KeptInArena, Kind, Scenario, Seen, Stepped,
};

/// A node of the graph.
#[derive(Clone, Copy, Debug)]
pub enum Node {
    /// A step asks which of these nodes to go to.
    Ask(&'static [usize]),
    /// A step goes on to this node without asking.
    Then(usize),
    /// The run ends on reaching it.
    End,
    /// A step that reaches it panics.
    Panics,
}

/// A graph walked from its node 0.
#[derive(Clone, Copy, Debug)]
pub struct Graph {
    pub nodes: &'static [Node],
    /// The nodes that break the invariant.
    pub broken: &'static [usize],
    /// The nodes that reach the case; none, and the graph names no case.
    pub reached: &'static [usize],
    /// Its walkers are compared by what they do, not whole.
    pub by_behaviour: bool,
    /// Pairs `(a, b)`: the walk standing on node `a` digests as on node
    /// `b`, an unsound digest that leaves out which of the two it is.
    pub alias: &'static [(usize, usize)],
    pub bounds: Bounds,
}

impl Graph {
    /// The graph of `nodes`, which breaks nothing and reaches no case.
    pub fn new(nodes: &'static [Node]) -> Self {
        Self {
            nodes,
            broken: &[],
            reached: &[],
            by_behaviour: false,
            alias: &[],
            bounds: Bounds::new(),
        }
    }
}

/// The world of a graph: where the walk stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walker {
    pub chooser: Chooser,
    pub at: usize,
}

impl Scenario for Graph {
    type World = Walker;

    fn build(&self, chooser: Chooser) -> Walker {
        Walker { chooser, at: 0 }
    }

    fn chooser<'w>(&self, world: &'w Walker) -> &'w Chooser {
        &world.chooser
    }

    fn chooser_mut<'w>(&self, world: &'w mut Walker) -> &'w mut Chooser {
        &mut world.chooser
    }

    fn step(&self, world: &mut Walker) -> Stepped {
        world.at = match self.nodes[world.at] {
            Node::Ask(next) => next[world.chooser.below(Kind::Act, next.len() as u64) as usize],
            Node::Then(next) => next,
            Node::End | Node::Panics => unreachable!("a run ends on reaching an end"),
        };
        match self.nodes[world.at] {
            Node::End => Stepped::Ended,
            Node::Panics => panic!("the walk reached the node {}", world.at),
            Node::Ask(_) | Node::Then(_) => Stepped::Going,
        }
    }

    fn digest(&self, world: &Walker, d: &mut Digester) {
        let at = self.alias.iter().find(|(a, _)| *a == world.at);
        d.add(&at.map_or(world.at, |(_, b)| *b));
        world.chooser.digest(d);
    }

    fn same(&self, a: &Walker, b: &Walker) -> Option<bool> {
        (!self.by_behaviour).then(|| a.at == b.at && a.chooser.same(&b.chooser))
    }

    fn seen(&self, world: &Walker) -> Seen {
        let mut seen = Seen::new().settled(true);
        if self.broken.contains(&world.at) {
            seen = seen.broken(0);
        }
        if self.reached.contains(&world.at) {
            seen = seen.reached(0);
        }
        let script = world.chooser.script();
        if script.is_some_and(|s| s.given().len() != s.asked().len()) {
            seen = seen.broken(1);
        }
        seen
    }

    fn invariants(&self) -> &'static [&'static str] {
        &[
            "the walk never stands on a broken node",
            "every decision asked has its answer given",
        ]
    }

    fn cases(&self) -> &'static [&'static str] {
        if self.reached.is_empty() {
            &[]
        } else {
            &["the walk stands on the case's node"]
        }
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }
}

// SAFETY: a world of an index and a chooser, built and stepped in place;
// its steps print nothing and touch nothing outside it.
unsafe impl KeptInArena for Graph {}
