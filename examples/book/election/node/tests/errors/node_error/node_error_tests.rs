// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::error::Error;
use std::io;
use std::path::PathBuf;

use election_node::NodeError;

fn full() -> io::Error {
    io::Error::other("full")
}

#[test]
fn each_error_says_what_failed() {
    let path = PathBuf::from("v/node-1.vote");
    let cases = [
        (NodeError::UnknownNode(3), "the election has no node 3"),
        (
            NodeError::Port {
                node: 1,
                source: full(),
            },
            "the port of node 1 is not free: full",
        ),
        (NodeError::Socket(full()), "the socket failed: full"),
        (
            NodeError::File {
                path: path.clone(),
                source: full(),
            },
            "v/node-1.vote: full",
        ),
        (
            NodeError::BadVote {
                path,
                found: "x".to_owned(),
            },
            "v/node-1.vote holds \"x\", not a vote",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn an_error_of_the_system_is_the_source() {
    let port = NodeError::Port {
        node: 0,
        source: full(),
    };
    let file = NodeError::File {
        path: PathBuf::new(),
        source: full(),
    };
    for error in [port, NodeError::Socket(full()), file] {
        assert_eq!(error.source().unwrap().to_string(), "full");
    }
    assert!(NodeError::UnknownNode(3).source().is_none());
}
