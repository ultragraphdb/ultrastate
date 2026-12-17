// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use election::{Message, ID};

use crate::utils::wire::{addressee, decode, encode, sender, LENGTH};
use crate::NodeError;

/// How long [`Network::receive`] waits for a message.
const WAIT: Duration = Duration::from_millis(50);

/// A node's connection to the others: one UDP port per node, all on this machine. UDP may lose,
/// repeat and reorder messages, as the specification allows.
#[derive(Debug)]
pub struct Network {
    socket: UdpSocket,
    me: i32,
    port: u16,
}

impl Network {
    /// Connects node `me`, where node `p` has the port `port + p`. A port admits one process, so
    /// no node runs twice.
    ///
    /// # Errors
    /// [`NodeError::UnknownNode`] when the election has no node `me`, and [`NodeError::Port`] when
    /// its port is not free.
    pub fn connect(me: i32, port: u16) -> Result<Self, NodeError> {
        let address = address(me, port).ok_or(NodeError::UnknownNode(me))?;
        let socket = UdpSocket::bind(address)
            .and_then(|socket| socket.set_read_timeout(Some(WAIT)).map(|()| socket))
            .map_err(|source| NodeError::Port { node: me, source })?;
        Ok(Self { socket, me, port })
    }

    /// Sends `message` to its addressee. A message that cannot be sent counts as lost.
    pub fn send(&self, message: Message) {
        if let Some(to) = address(addressee(message), self.port) {
            drop(self.socket.send_to(&encode(message), to));
        }
    }

    /// The next message, if one arrives soon. Anything else than a message to this node, from the
    /// port of the node it names, is ignored.
    ///
    /// # Errors
    /// [`NodeError::Socket`] when the socket fails.
    pub fn receive(&self) -> Result<Option<Message>, NodeError> {
        let mut bytes = [0; LENGTH + 1];
        let (length, from) = match self.socket.recv_from(&mut bytes) {
            Ok(received) => received,
            Err(error) if is_silence(&error) => return Ok(None),
            Err(error) => return Err(NodeError::Socket(error)),
        };
        Ok(bytes
            .get(..length)
            .and_then(decode)
            .filter(|&m| addressee(m) == self.me && address(sender(m), self.port) == Some(from)))
    }
}

/// The address of `node`, or `None` when the election has no such node or the port no such number.
fn address(node: i32, port: u16) -> Option<SocketAddr> {
    let offset = u16::try_from(node).ok().filter(|_| ID.contains(&node))?;
    Some((Ipv4Addr::LOCALHOST, port.checked_add(offset)?).into())
}

/// Whether `error` only says that no message came.
fn is_silence(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    )
}
