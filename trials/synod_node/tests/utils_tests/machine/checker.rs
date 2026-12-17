// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checker beside the program.

use super::Rule;
use crate::utils_tests::{deliver::name, Disk, GROUP};
use paxos_single::{init_node, step, Event, Node, NO_DECREE};
use synod_node::{addressee, Frame, Identity, StoredNode};

/// What the checker knows, from its own calls of `step` and from what it sees on the disk.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Checker {
    identity: Identity,
    /// Whether the program has reported its record as made.
    made: bool,
    /// The node the program has to have.
    node: Option<Node>,
    /// The records of which one has to be there after a crash: the one before the step under way and
    /// the one after it, or the latter alone once something has left.
    allowed: Vec<StoredNode>,
    /// What the step under way gave and has not left yet.
    message: Option<(i32, Vec<u8>)>,
    decree: Option<i32>,
    /// The rule that broke first.
    broken: Option<Rule>,
}

impl Checker {
    /// Of a machine that is switched off, its disk holding `disk`.
    pub fn new(identity: Identity, made: bool, disk: &Disk) -> Self {
        let first = StoredNode::of(&init_node(identity.me()));
        let allowed = vec![disk.stored(&identity).unwrap_or(first)];
        Self {
            identity,
            made,
            node: None,
            allowed,
            message: None,
            decree: None,
            broken: None,
        }
    }

    pub const fn made(&self) -> bool {
        self.made
    }

    pub const fn node(&self) -> Option<Node> {
        self.node
    }

    pub const fn broken(&self) -> Option<Rule> {
        self.broken
    }

    /// `rule` is broken unless `holds`.
    pub fn require(&mut self, holds: bool, rule: Rule) {
        if !holds && self.broken.is_none() {
            self.broken = Some(rule);
        }
    }

    /// The program makes its record.
    pub fn creates(&mut self) {
        self.node = None;
    }

    /// The program has reported its record as made.
    pub fn has_made(&mut self) {
        self.made = true;
    }

    /// The program starts, and `disk` is what it can read.
    pub fn starts(&mut self, disk: &Disk) {
        let me = self.identity.me();
        let stored = disk.stored(&self.identity).and_then(|s| s.node(me));
        self.node = stored.map(|node| step(node, Event::forget()).node());
        self.message = None;
        self.decree = self.node.and_then(|node| decided(&node));
    }

    /// The program goes on from `node`, at rest.
    pub fn resumes(&mut self, node: Node) {
        self.node = Some(node);
        self.allowed = vec![StoredNode::of(&node)];
    }

    /// The program takes `event`; returns its name.
    pub fn takes(&mut self, event: Event) -> &'static str {
        let before = self.node.unwrap();
        let out = step(before, event);
        let after = out.node();
        self.node = Some(after);
        let sent = |m| (addressee(m), Frame::of(GROUP, m).bytes().to_vec());
        self.message = out.out().map(sent);
        self.decree = decided(&after).filter(|_| after.outcome() != before.outcome());
        self.allowed = vec![StoredNode::of(&before), StoredNode::of(&after)];
        self.allowed.dedup();
        name(event)
    }

    /// A message has left.
    pub fn sent(&mut self, to: i32, bytes: Vec<u8>) {
        let due = self.message.take();
        self.require(due == Some((to, bytes)), Rule::OnlyStep);
        self.left();
    }

    /// A decree was told.
    pub fn told(&mut self, decree: i32) {
        let due = self.decree.take();
        self.require(due == Some(decree), Rule::OnlyStep);
        self.left();
    }

    /// Whoever heard of the node relies on it now.
    fn left(&mut self) {
        self.allowed = self.node.iter().map(StoredNode::of).collect();
    }

    /// The program waits for an event, `node` its node. `rule` is the one that says which node.
    pub fn rests(&mut self, node: Option<&Node>, rule: Rule) {
        self.require(node.is_some() && node == self.node.as_ref(), rule);
        let nothing_due = self.message.is_none() && self.decree.is_none();
        self.require(nothing_due, Rule::Works);
        self.left();
    }

    /// The machine was cut off, and `disk` is what it shows now.
    pub fn crashed(&mut self, disk: &Disk) {
        let first = StoredNode::of(&init_node(self.identity.me()));
        let rule = if self.allowed == [first] {
            Rule::FirstStored
        } else {
            Rule::StoredFirst
        };
        let holds = match disk.stored(&self.identity) {
            Some(stored) => self.allowed.contains(&stored),
            None => !self.made && disk.record.is_none(),
        };
        self.require(holds, rule);
    }
}

/// The decree the node knows to be decided.
fn decided(node: &Node) -> Option<i32> {
    Some(node.outcome()).filter(|decree| *decree != NO_DECREE)
}
