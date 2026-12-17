// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use election::{step, Event, Message, Node, ID, NO_VOTE};
use election_node::{NodeError, StoredNode, VoteFile};

use crate::utils_tests::Votes;

/// Delivers `message` to its addressee, `to`, and returns the answer.
fn deliver(to: &mut StoredNode, message: Message) -> Option<Message> {
    to.take(Event::from(message)).unwrap()
}

/// `node` asks `voter`, receives its answer, if any, and counts its votes.
fn campaign(node: &mut StoredNode, voter: &mut StoredNode) {
    let event = Event::campaign(voter.node().me()).unwrap();
    let request = node.take(event).unwrap().unwrap();
    if let Some(grant) = deliver(voter, request) {
        assert_eq!(deliver(node, grant), None);
    }
    assert_eq!(node.take(Event::win()).unwrap(), None);
}

/// Node 1 votes for node 0, crashes, and campaigns for node 2's vote. `forget` removes its file
/// in between. Gives whether nodes 0 and 1 lead.
fn crash_of_a_voter(votes: &Votes, forget: bool) -> (bool, bool) {
    let mut nodes = ID.map(|me| StoredNode::open(me, votes.path()).unwrap());
    let [zero, one, two] = &mut nodes;
    campaign(zero, one);
    if forget {
        std::fs::remove_file(votes.vote(1)).unwrap();
    }
    *one = StoredNode::open(1, votes.path()).unwrap();
    if let Some(request) = one.take(Event::campaign(2).unwrap()).unwrap() {
        let grant = deliver(two, request).unwrap();
        assert_eq!(deliver(one, grant), None);
    }
    assert_eq!(one.take(Event::win()).unwrap(), None);
    (zero.node().leader(), one.node().leader())
}

#[test]
fn a_stored_vote_prevents_a_second_leader() {
    let votes = Votes::new("kept");
    assert_eq!(crash_of_a_voter(&votes, false), (true, false));
}

#[test]
fn a_lost_vote_elects_a_second_leader() {
    let votes = Votes::new("lost");
    assert_eq!(crash_of_a_voter(&votes, true), (true, true));
}

#[test]
fn a_restart_does_what_the_specification_says_of_a_crash() {
    for me in ID {
        let votes = Votes::new(&format!("restart-{me}"));
        for vote in [NO_VOTE].into_iter().chain(ID) {
            if vote != NO_VOTE {
                VoteFile::new(votes.path(), me).store(vote).unwrap();
            }
            let restarted = StoredNode::open(me, votes.path()).unwrap().node();
            for backers in 0..8 {
                for leader in [false, true] {
                    let node = Node::try_new(me, vote, backers, leader).unwrap();
                    assert_eq!(restarted, step(node, Event::crash()).node());
                }
            }
        }
    }
}

#[test]
fn a_message_is_returned_only_once_the_vote_is_stored() {
    let votes = Votes::new("first-stored");
    let mut node = StoredNode::open(1, votes.path()).unwrap();
    let grant = node.take(Event::ask(1, 0).unwrap()).unwrap();
    assert_eq!(grant, Message::grant(0, 1));
    assert_eq!(std::fs::read_to_string(votes.vote(1)).unwrap(), "0");
}

#[test]
fn a_vote_that_cannot_be_stored_is_not_cast() {
    let votes = Votes::new("not-cast");
    let mut node = StoredNode::open(1, votes.path()).unwrap();
    let before = node.node();
    std::fs::remove_dir_all(votes.path()).unwrap();
    let outcome = node.take(Event::ask(1, 0).unwrap());
    assert!(matches!(outcome, Err(NodeError::File { .. })));
    assert_eq!(node.node(), before);
}

#[test]
fn an_unknown_node_is_refused() {
    let votes = Votes::new("unknown");
    let outcome = StoredNode::open(3, votes.path());
    assert!(matches!(outcome, Err(NodeError::UnknownNode(3))));
}
