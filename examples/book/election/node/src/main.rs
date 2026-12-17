// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `election_node`: runs one node of the election until it is stopped, and prints its state after
//! each change.
//!
//! ```text
//! election_node <node> <folder> [<port>]
//! ```
//!
//! `folder` must exist; it holds the node's vote. Node `p` listens on `port + p` of this machine,
//! 47100 + `p` by default.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use election_node::{NodeError, Runner, Status};

/// The port of node 0.
const PORT: u16 = 47100;

/// How long a node listens before it campaigns.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() -> ExitCode {
    let Some((node, folder, port)) = arguments() else {
        eprintln!("usage: election_node <node> <folder> [<port>]");
        return ExitCode::from(2);
    };
    let Err(error) = run(node, &folder, port);
    eprintln!("election_node: {error}");
    ExitCode::FAILURE
}

/// The node, its folder and the port of node 0, from the command line.
fn arguments() -> Option<(i32, PathBuf, u16)> {
    let mut words = std::env::args().skip(1);
    let node = words.next()?.parse().ok()?;
    let folder = PathBuf::from(words.next()?);
    let port = words.next().map_or(Some(PORT), |word| word.parse().ok())?;
    words.next().is_none().then_some((node, folder, port))
}

/// Runs the node until an error stops it.
fn run(me: i32, folder: &Path, port: u16) -> Result<std::convert::Infallible, NodeError> {
    let mut runner = Runner::start(me, folder, port, PATIENCE)?;
    let mut shown = runner.node();
    println!("{}", Status::new(shown));
    loop {
        runner.turn()?;
        if runner.node() != shown {
            shown = runner.node();
            println!("{}", Status::new(shown));
        }
    }
}
