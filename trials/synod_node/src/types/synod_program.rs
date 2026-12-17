// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `SynodProgram`.

use crate::{
    addressee, Busy, Frame, Identity, NodeIo, ReceiveError, Status, Store, StoreStatus, StoredNode,
};
use paxos_single::{init_node, step, Event, LocalEvent, Message, Node, NO_DECREE};

/// One node of the Synod with its disk and its network.
///
/// Each event is one call of `step`. If it changes a field that must survive a crash, the program
/// stores the node and takes no other event until it is on the disk. Only then does the message of
/// this step leave, and the decree become known.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SynodProgram {
    identity: Identity,
    store: Store,
    phase: Phase,
    /// What leaves once the store holds the node.
    message: Option<Message>,
    decree: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Phase {
    /// The store is being made; the program takes no step.
    Making,
    /// The node is being read.
    Starting,
    Running(Node),
}

impl SynodProgram {
    /// Makes the store of a new node, and ends: [`Status::Made`].
    ///
    /// To be repeated until it has ended so, and never after that: if the disk was lost or replaced
    /// since, it would make the node forget what it promised. A record that is there stays.
    pub fn create(identity: Identity, io: &mut impl NodeIo) -> Self {
        let first = StoredNode::of(&init_node(identity.me()));
        let store = Store::create(identity, first, io);
        Self::new(identity, store, Phase::Making)
    }

    /// Runs a node whose store was made, from what it stored last.
    pub fn start(identity: Identity, io: &mut impl NodeIo) -> Self {
        let store = Store::open(identity, io);
        Self::new(identity, store, Phase::Starting)
    }

    fn new(identity: Identity, store: Store, phase: Phase) -> Self {
        Self {
            identity,
            store,
            phase,
            message: None,
            decree: None,
        }
    }

    /// Goes on with what is under way, and says what the program is doing.
    pub fn poll(&mut self, io: &mut impl NodeIo) -> Status {
        match (self.store.poll(io), self.phase) {
            (StoreStatus::Working(_), _) => Status::Working,
            (StoreStatus::Refused, _) => Status::Refused,
            (StoreStatus::Failed, _) => Status::Stopped,
            (StoreStatus::Held, Phase::Making) => Status::Made,
            (StoreStatus::Held, Phase::Starting) => self.restart(io),
            (StoreStatus::Held, Phase::Running(node))
                if cfg!(ultrastate_mutant = "node_two_writes")
                    && *self.store.held() != StoredNode::of(&node) =>
            {
                self.store.put(StoredNode::of(&node), io);
                Status::Working
            }
            (StoreStatus::Held, Phase::Running(_)) => {
                self.release(io);
                Status::Ready
            }
        }
    }

    /// Takes a local event. Which and when is the caller's choice: none can do harm.
    ///
    /// # Errors
    /// [`Busy`] unless the status is [`Status::Ready`].
    pub fn local(&mut self, event: LocalEvent, io: &mut impl NodeIo) -> Result<(), Busy> {
        self.take(event.into(), io)
    }

    /// Takes the bytes of a message.
    ///
    /// # Errors
    /// [`ReceiveError`] if they are not a message for this node, or the status is not
    /// [`Status::Ready`]. Nothing has changed then.
    pub fn receive(&mut self, bytes: &[u8], io: &mut impl NodeIo) -> Result<(), ReceiveError> {
        let message = Frame::read(bytes, &self.identity)?;
        self.take(message.into(), io)?;
        Ok(())
    }

    /// The node, once it has been read.
    #[must_use]
    pub const fn node(&self) -> Option<&Node> {
        match &self.phase {
            Phase::Running(node) => Some(node),
            Phase::Making | Phase::Starting => None,
        }
    }

    /// The node as the last one stored, with the other fields as a crash leaves them.
    fn restart(&mut self, io: &mut impl NodeIo) -> Status {
        let Some(stored) = self.store.held().node(self.identity.me()) else {
            return Status::Refused;
        };
        let node = step(stored, Event::forget()).node();
        self.phase = Phase::Running(node);
        // The crash may have come between the store and the telling.
        self.decree = decided(&node);
        self.release(io);
        Status::Ready
    }

    fn take(&mut self, event: Event, io: &mut impl NodeIo) -> Result<(), Busy> {
        // `poll` first lets out what still waits for the store.
        let status = self.poll(io);
        let Phase::Running(node) = self.phase else {
            return Err(Busy);
        };
        if status != Status::Ready && !cfg!(ultrastate_mutant = "node_sends_early") {
            return Err(Busy);
        }
        let after = step(node, event);
        let next = after.node();
        self.phase = Phase::Running(next);
        self.message = after.out();
        if next.outcome() != node.outcome() {
            self.decree = decided(&next);
        }
        let stored = StoredNode::of(&next);
        if stored == *self.store.held() {
            if cfg!(ultrastate_mutant = "node_drops_node") {
                self.phase = Phase::Running(node);
            }
            self.release(io);
        } else if cfg!(ultrastate_mutant = "node_two_writes") {
            let [outcome, last_tried, prev_bal, _, next_bal] = *stored.fields();
            let half = [outcome, last_tried, prev_bal, node.prev_dec(), next_bal];
            self.store.put(StoredNode::from_fields(half), io);
        } else {
            self.store.put(stored, io);
        }
        if cfg!(ultrastate_mutant = "node_tells_early") {
            self.release(io);
        }
        Ok(())
    }

    /// Lets out what waited for the store.
    fn release(&mut self, io: &mut impl NodeIo) {
        if let Some(message) = self.message.take() {
            let frame = Frame::of(self.identity.group(), message);
            io.send(addressee(message), frame.bytes());
        }
        if let Some(decree) = self.decree.take() {
            io.tell(decree);
        }
    }
}

/// The decree the node knows to be decided.
fn decided(node: &Node) -> Option<i32> {
    Some(node.outcome()).filter(|decree| *decree != NO_DECREE)
}
