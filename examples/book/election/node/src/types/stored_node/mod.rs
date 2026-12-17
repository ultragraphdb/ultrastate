// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use election::{step, Event, Message, Node};

use crate::{NodeError, VoteFile};

/// A node that stores its vote before anyone can learn of it.
#[derive(Debug)]
pub struct StoredNode {
    node: Node,
    file: VoteFile,
}

impl StoredNode {
    /// Starts node `me`, or restarts it after a crash: with the vote `folder` holds, and
    /// everything else lost.
    ///
    /// # Errors
    /// [`NodeError::UnknownNode`] when the election has no node `me`, and the errors of
    /// [`VoteFile::load`].
    pub fn open(me: i32, folder: &Path) -> Result<Self, NodeError> {
        let file = VoteFile::new(folder, me);
        let node = Node::try_new(me, file.load()?, 0, false).ok_or(NodeError::UnknownNode(me))?;
        Ok(Self { node, file })
    }

    /// The node as it is now.
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// Takes `event`, and returns the message to send. A new vote is stored before this returns.
    ///
    /// # Errors
    /// Those of [`VoteFile::store`]. The node is then unchanged, and there is no message.
    pub fn take(&mut self, event: Event) -> Result<Option<Message>, NodeError> {
        let next = step(self.node, event);
        if next.node().vote() != self.node.vote() {
            self.file.store(next.node().vote())?;
        }
        self.node = next.node();
        Ok(next.out())
    }
}
