// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::NodeError;

impl fmt::Display for NodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownNode(node) => write!(f, "the election has no node {node}"),
            Self::Port { node, source } => {
                write!(f, "the port of node {node} is not free: {source}")
            }
            Self::Socket(source) => write!(f, "the socket failed: {source}"),
            Self::File { path, source } => write!(f, "{}: {source}", path.display()),
            Self::BadVote { path, found } => {
                write!(f, "{} holds {found:?}, not a vote", path.display())
            }
        }
    }
}
