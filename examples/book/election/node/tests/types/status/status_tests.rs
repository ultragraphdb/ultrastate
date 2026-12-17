// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use election::{Node, NO_VOTE};
use election_node::Status;

#[test]
fn a_status_names_the_vote_the_backers_and_the_leader() {
    let text = |vote, backers, leader| {
        Status::new(Node::try_new(1, vote, backers, leader).unwrap()).to_string()
    };
    assert_eq!(text(NO_VOTE, 0, false), "node 1: has not voted");
    assert_eq!(text(0, 0, false), "node 1: voted for 0");
    assert_eq!(
        text(1, 0b110, true),
        "node 1: voted for 1, has the votes of 1 2, LEADS"
    );
}
