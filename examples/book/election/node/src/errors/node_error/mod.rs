// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod node_error_display;
mod node_error_error;

use std::io;
use std::path::PathBuf;

/// Why a node cannot start or go on.
#[derive(Debug)]
pub enum NodeError {
    /// The election has no node of this number.
    UnknownNode(i32),
    /// The node's port is not free: the node already runs, or another program uses the port.
    Port {
        /// The node.
        node: i32,
        /// The system's error.
        source: io::Error,
    },
    /// The socket failed while the node waited for a message.
    Socket(io::Error),
    /// The vote cannot be read or stored.
    File {
        /// The vote's file.
        path: PathBuf,
        /// The system's error.
        source: io::Error,
    },
    /// The file holds something else than the number of a node.
    BadVote {
        /// The vote's file.
        path: PathBuf,
        /// What it holds.
        found: String,
    },
}
