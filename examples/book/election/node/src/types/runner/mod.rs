// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;
use std::time::{Duration, Instant};

use election::{Event, Node, ID};

use crate::{Network, NodeError, StoredNode};

/// The pause between two campaigns of a node.
const PAUSE: Duration = Duration::from_millis(500);

/// A running node: it receives, takes events, sends, and campaigns when no one leads in time.
#[derive(Debug)]
pub struct Runner {
    network: Network,
    node: StoredNode,
    campaign: Instant,
}

impl Runner {
    /// Starts or restarts node `me` with its vote in `folder`, at `port + me`. It listens for
    /// `patience` before it campaigns.
    ///
    /// # Errors
    /// Those of [`Network::connect`] and [`StoredNode::open`].
    pub fn start(me: i32, folder: &Path, port: u16, patience: Duration) -> Result<Self, NodeError> {
        // The port comes first: as long as another process runs this node, its vote may change.
        let network = Network::connect(me, port)?;
        let node = StoredNode::open(me, folder)?;
        Ok(Self {
            network,
            node,
            campaign: Instant::now() + patience,
        })
    }

    /// The node as it is now.
    #[must_use]
    pub fn node(&self) -> Node {
        self.node.node()
    }

    /// Takes a message if one arrives soon, and campaigns if it is time.
    ///
    /// # Errors
    /// Those of [`Network::receive`] and [`StoredNode::take`].
    pub fn turn(&mut self) -> Result<(), NodeError> {
        if let Some(message) = self.network.receive()? {
            self.take(Event::from(message))?;
            self.take(Event::win())?;
        }
        if !self.node().leader() && Instant::now() >= self.campaign {
            self.campaign = Instant::now() + PAUSE;
            let me = self.node().me();
            for to in ID.into_iter().filter(|&to| to != me) {
                if let Some(event) = Event::campaign(to) {
                    self.take(event)?;
                }
            }
        }
        Ok(())
    }

    /// Takes `event`, then sends the message it causes.
    fn take(&mut self, event: Event) -> Result<(), NodeError> {
        if let Some(message) = self.node.take(event)? {
            self.network.send(message);
        }
        Ok(())
    }
}
