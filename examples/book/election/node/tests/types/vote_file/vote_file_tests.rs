// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use election::{ID, NO_VOTE};
use election_node::{NodeError, VoteFile};

use crate::utils_tests::Votes;

#[test]
fn a_node_that_never_stored_has_not_voted() {
    let votes = Votes::new("never-stored");
    assert_eq!(VoteFile::new(votes.path(), 1).load().unwrap(), NO_VOTE);
}

#[test]
fn a_stored_vote_is_loaded_and_replaced() {
    let votes = Votes::new("stored");
    let file = VoteFile::new(votes.path(), 1);
    for vote in ID {
        file.store(vote).unwrap();
        assert_eq!(VoteFile::new(votes.path(), 1).load().unwrap(), vote);
    }
    assert_eq!(VoteFile::new(votes.path(), 2).load().unwrap(), NO_VOTE);
}

#[test]
fn a_draft_left_by_a_crash_does_not_count() {
    let votes = Votes::new("draft");
    let file = VoteFile::new(votes.path(), 1);
    file.store(0).unwrap();
    std::fs::write(votes.path().join("node-1.draft"), "2").unwrap();
    assert_eq!(file.load().unwrap(), 0);
}

#[test]
fn anything_else_than_a_vote_is_refused() {
    let votes = Votes::new("refused");
    let file = VoteFile::new(votes.path(), 1);
    for text in ["", "3", "-1", "1\n", "one"] {
        std::fs::write(votes.vote(1), text).unwrap();
        let error = file.load().unwrap_err();
        assert!(matches!(&error, NodeError::BadVote { found, .. } if found == text));
    }
}

#[test]
fn a_file_that_cannot_be_used_is_an_error() {
    let votes = Votes::new("unusable");
    let missing = VoteFile::new(&votes.path().join("missing"), 1);
    assert!(matches!(missing.store(0), Err(NodeError::File { .. })));
    std::fs::create_dir(votes.vote(1)).unwrap();
    let folder = VoteFile::new(votes.path(), 1);
    assert!(matches!(folder.load(), Err(NodeError::File { .. })));
}
