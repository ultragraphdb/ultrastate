// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::{Duration, Instant};

use election::{Node, ID, NO_VOTE};
use election_node::{NodeError, Runner};

use crate::utils_tests::{three_ports, Votes};

/// Longer than any test.
const NEVER: Duration = Duration::from_secs(3600);

/// Lets `runners` take turns until one of them leads, for at most ten seconds.
fn elect(runners: &mut [Runner]) -> Node {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        for runner in &mut *runners {
            runner.turn().unwrap();
            if runner.node().leader() {
                return runner.node();
            }
        }
    }
    panic!("no node leads");
}

#[test]
fn a_campaign_elects_a_leader_that_can_restart() {
    let votes = Votes::new("elects");
    let port = three_ports();
    let start = |me| {
        let patience = if me == 0 { Duration::ZERO } else { NEVER };
        Runner::start(me, votes.path(), port, patience).unwrap()
    };
    let mut runners = Vec::from(ID.map(start));
    assert_eq!(elect(&mut runners).me(), 0);

    drop(runners.remove(0));
    runners.push(start(0));
    let restarted = runners[2].node();
    assert_eq!((restarted.vote(), restarted.leader()), (0, false));
    assert_eq!(elect(&mut runners).me(), 0);
}

#[test]
fn a_node_campaigns_only_when_its_patience_ends() {
    let votes = Votes::new("patience");
    let mut runner = Runner::start(2, votes.path(), three_ports(), NEVER).unwrap();
    runner.turn().unwrap();
    assert_eq!(runner.node().vote(), NO_VOTE);
}

#[test]
fn a_node_that_cannot_start_says_why() {
    let votes = Votes::new("cannot-start");
    let port = three_ports();
    std::fs::write(votes.vote(1), "x").unwrap();
    let bad_vote = Runner::start(1, votes.path(), port, NEVER);
    assert!(matches!(bad_vote, Err(NodeError::BadVote { .. })));
    let _first = Runner::start(0, votes.path(), port, NEVER).unwrap();
    let twice = Runner::start(0, votes.path(), port, NEVER);
    assert!(matches!(twice, Err(NodeError::Port { node: 0, .. })));
}
