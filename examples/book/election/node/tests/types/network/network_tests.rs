// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::net::{Ipv4Addr, UdpSocket};

use election::Message;
use election_node::{Network, NodeError};

use crate::utils_tests::three_ports;

#[test]
fn a_message_reaches_its_addressee() {
    let port = three_ports();
    let zero = Network::connect(0, port).unwrap();
    let one = Network::connect(1, port).unwrap();
    for message in [Message::ask(1, 0), Message::grant(1, 0)] {
        zero.send(message.unwrap());
        assert_eq!(one.receive().unwrap(), message);
    }
    assert_eq!(one.receive().unwrap(), None);
    assert_eq!(zero.receive().unwrap(), None);
}

#[test]
fn a_message_to_a_stopped_node_is_lost() {
    let port = three_ports();
    let zero = Network::connect(0, port).unwrap();
    zero.send(Message::ask(1, 0).unwrap());
    assert_eq!(zero.receive().unwrap(), None);
}

#[test]
fn anything_else_than_a_message_to_this_node_is_ignored() {
    let port = three_ports();
    let one = Network::connect(1, port).unwrap();
    let zero = UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    let ignored: [&[u8]; 7] = [
        b"",
        &[b'A', 1],
        &[b'A', 1, 0, 0],
        &[b'X', 1, 0],
        &[b'A', 1, 3],
        &[b'A', 2, 0],
        &[b'A', 1, 2],
    ];
    for bytes in ignored {
        assert_eq!(
            zero.send_to(bytes, (Ipv4Addr::LOCALHOST, port + 1))
                .unwrap(),
            bytes.len()
        );
        assert_eq!(one.receive().unwrap(), None, "{bytes:?}");
    }
    let sent = zero.send_to(&[b'A', 1, 0], (Ipv4Addr::LOCALHOST, port + 1));
    assert_eq!(sent.unwrap(), 3);
    assert_eq!(one.receive().unwrap(), Message::ask(1, 0));
}

#[test]
fn a_node_runs_only_once() {
    let port = three_ports();
    let first = Network::connect(1, port).unwrap();
    let second = Network::connect(1, port);
    assert!(matches!(second, Err(NodeError::Port { node: 1, .. })));
    drop(first);
    assert!(Network::connect(1, port).is_ok());
}

#[test]
fn a_node_without_an_address_is_refused() {
    for (me, port) in [(-1, 1), (3, 1), (1, u16::MAX)] {
        let outcome = Network::connect(me, port);
        assert!(matches!(outcome, Err(NodeError::UnknownNode(node)) if node == me));
    }
}
