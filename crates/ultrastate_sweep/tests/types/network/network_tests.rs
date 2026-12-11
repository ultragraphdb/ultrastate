// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The messages in flight in each kind of network, and the network's names.

use std::collections::BTreeSet;
use std::str::FromStr;
use ultrastate_sweep::{Envelope, Id, Network};

fn envelope(src: usize, dst: usize, msg: char) -> Envelope<char> {
    Envelope::new(Id::from(src), Id::from(dst), msg)
}

/// The same four sends: 'a' twice and 'b' from 0 to 1, 'c' from 1 to 0.
fn sends() -> Vec<Envelope<char>> {
    vec![
        envelope(0, 1, 'a'),
        envelope(0, 1, 'b'),
        envelope(0, 1, 'a'),
        envelope(1, 0, 'c'),
    ]
}

fn all(network: &Network<char>) -> Vec<(usize, usize, char)> {
    let mut all: Vec<_> = network
        .iter_all()
        .map(|e| (usize::from(e.src()), usize::from(e.dst()), **e.msg()))
        .collect();
    all.sort_unstable();
    all
}

fn deliverable(network: &Network<char>) -> Vec<(usize, usize, char)> {
    let mut deliverable: Vec<_> = network
        .iter_deliverable()
        .map(|e| (usize::from(e.src()), usize::from(e.dst()), **e.msg()))
        .collect();
    deliverable.sort_unstable();
    deliverable
}

#[test]
fn can_enumerate_and_parse_names() {
    assert_eq!(
        Network::<()>::names()
            .into_iter()
            .map(Network::<()>::from_str)
            .map(Result::unwrap)
            .collect::<BTreeSet<_>>(),
        [
            Network::new_ordered([]),
            Network::new_unordered_duplicating([]),
            Network::new_unordered_nonduplicating([]),
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        Network::<()>::from_str("lossy"),
        Err("unable to parse network name: lossy".to_owned())
    );
}

#[test]
fn a_duplicating_network_holds_each_message_once() {
    let network = Network::new_unordered_duplicating(sends());
    assert_eq!(network.len(), 3);
    assert_eq!(all(&network), vec![(0, 1, 'a'), (0, 1, 'b'), (1, 0, 'c')]);
    assert_eq!(deliverable(&network), all(&network));
}

#[test]
fn a_nonduplicating_network_holds_each_copy() {
    let network = Network::new_unordered_nonduplicating(sends());
    assert_eq!(network.len(), 4);
    assert_eq!(
        all(&network),
        vec![(0, 1, 'a'), (0, 1, 'a'), (0, 1, 'b'), (1, 0, 'c')]
    );
    assert_eq!(
        deliverable(&network),
        vec![(0, 1, 'a'), (0, 1, 'b'), (1, 0, 'c')]
    );
}

#[test]
fn an_ordered_network_holds_each_flow_in_order() {
    let network = Network::new_ordered(sends());
    assert_eq!(network.len(), 4);
    let in_order: Vec<_> = network.iter_all().map(|e| **e.msg()).collect();
    assert_eq!(in_order, vec!['a', 'b', 'a', 'c']);
    assert_eq!(deliverable(&network), vec![(0, 1, 'a'), (1, 0, 'c')]);
}

#[test]
fn an_empty_network_is_empty() {
    for network in [
        Network::<char>::new_ordered([]),
        Network::new_unordered_duplicating([]),
        Network::new_unordered_nonduplicating([]),
    ] {
        assert!(network.is_empty());
        assert_eq!(network.iter_all().count(), 0);
        assert_eq!(network.iter_deliverable().count(), 0);
    }
    assert!(!Network::new_ordered(sends()).is_empty());
}

#[test]
fn a_duplicating_network_keeps_the_last_message_delivered() {
    let last = Some(envelope(1, 0, 'c'));
    let network = Network::new_unordered_duplicating_with_last_msg(sends(), last);
    assert_ne!(network, Network::new_unordered_duplicating(sends()));
    assert_eq!(network.len(), 3);
}
