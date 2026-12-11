// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Identifiers rewritten in containers and networks.

use ultrastate_sweep::{Envelope, Id, Network, Rewrite, RewritePlan};

#[test]
fn can_rewrite_id_vec() {
    let original = Id::vec_from(vec![1, 2, 2]);
    assert_eq!(
        original.rewrite(&RewritePlan::<Id, _>::from_values_to_sort(&vec![2, 0, 1])),
        Id::vec_from(vec![0, 1, 1])
    );
    assert_eq!(
        original.rewrite(&RewritePlan::<Id, _>::from_values_to_sort(&vec![0, 2, 1])),
        Id::vec_from(vec![2, 1, 1])
    );
}

#[test]
#[rustfmt::skip]
fn can_rewrite_network() {
    let original: Network<_> = Network::new_unordered_duplicating([
        // Id(0) sends peers "Write(X)" and receives two acks.
        Envelope::new(0.into(), 1.into(), "Write(X)"),
        Envelope::new(0.into(), 2.into(), "Write(X)"),
        Envelope::new(1.into(), 0.into(), "Ack(X)"),
        Envelope::new(2.into(), 0.into(), "Ack(X)"),

        // Id(2) sends peers "Write(Y)" and receives one ack.
        Envelope::new(2.into(), 0.into(), "Write(Y)"),
        Envelope::new(2.into(), 1.into(), "Write(Y)"),
        Envelope::new(1.into(), 2.into(), "Ack(Y)"),
    ]);
    assert_eq!(
        original.rewrite(&RewritePlan::from_values_to_sort(&vec![2, 0, 1])),
        Network::new_unordered_duplicating([
            // Id(2) sends peers "Write(X)" and receives two acks.
            Envelope::new(2.into(), 0.into(), "Write(X)"),
            Envelope::new(2.into(), 1.into(), "Write(X)"),
            Envelope::new(0.into(), 2.into(), "Ack(X)"),
            Envelope::new(1.into(), 2.into(), "Ack(X)"),

            // Id(1) sends peers "Write(Y)" and receives one ack.
            Envelope::new(1.into(), 2.into(), "Write(Y)"),
            Envelope::new(1.into(), 0.into(), "Write(Y)"),
            Envelope::new(0.into(), 1.into(), "Ack(Y)"),
        ]));
    assert_eq!(
        original.rewrite(&RewritePlan::from_values_to_sort(&vec![0, 2, 1])),
        Network::new_unordered_duplicating([
            // Id(0) sends peers "Write(X)" and receives two acks.
            Envelope::new(0.into(), 2.into(), "Write(X)"),
            Envelope::new(0.into(), 1.into(), "Write(X)"),
            Envelope::new(2.into(), 0.into(), "Ack(X)"),
            Envelope::new(1.into(), 0.into(), "Ack(X)"),

            // Id(1) sends peers "Write(Y)" and receives one ack.
            Envelope::new(1.into(), 0.into(), "Write(Y)"),
            Envelope::new(1.into(), 2.into(), "Write(Y)"),
            Envelope::new(2.into(), 1.into(), "Ack(Y)"),
        ]));
}
