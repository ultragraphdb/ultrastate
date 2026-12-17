// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Frame`.

use crate::utils::{checksum, covered, get, put};
use crate::{addressee, FrameError, Identity};
use paxos_single::{Message, MessageCase};

/// The bytes of a message on the network.
pub const FRAME: usize = 40;

const GROUP: usize = 8;
const KIND: usize = 16;
const FIELDS: usize = 20;

/// A message as bytes: a checksum over all that follows, the number of the group, the kind of
/// message, and up to five fields. Numbers are little-endian, and fields not used are 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frame {
    bytes: [u8; FRAME],
}

impl Frame {
    /// `message`, sent in group `group`.
    #[must_use]
    pub fn of(group: u64, message: Message) -> Self {
        let (kind, fields) = parts(message);
        let mut bytes = [0; FRAME];
        put(&mut bytes, GROUP, &group.to_le_bytes());
        put(&mut bytes, KIND, &kind.to_le_bytes());
        for (at, field) in (FIELDS..).step_by(4).zip(fields) {
            put(&mut bytes, at, &field.to_le_bytes());
        }
        let sum = checksum(covered(&bytes));
        put(&mut bytes, 0, &sum.to_le_bytes());
        Self { bytes }
    }

    /// The bytes to send.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; FRAME] {
        &self.bytes
    }

    /// The message in `bytes`, if they are whole, unaltered, and meant for this node.
    ///
    /// # Errors
    /// [`FrameError`] says what is wrong with them.
    pub fn read(bytes: &[u8], identity: &Identity) -> Result<Message, FrameError> {
        let bytes: &[u8; FRAME] = bytes.try_into().map_err(|_| FrameError::Length)?;
        let sum = u64::from_le_bytes(get(bytes, 0));
        if sum != checksum(covered(bytes)) && !cfg!(ultrastate_mutant = "node_no_checksum") {
            return Err(FrameError::Checksum);
        }
        let group = u64::from_le_bytes(get(bytes, GROUP));
        if group != identity.group() && !cfg!(ultrastate_mutant = "node_old_group") {
            return Err(FrameError::Group);
        }
        let kind = u32::from_le_bytes(get(bytes, KIND));
        let field = |i: usize| i32::from_le_bytes(get(bytes, FIELDS + 4 * i));
        let fields = [field(0), field(1), field(2), field(3), field(4)];
        let message = message(kind, fields).ok_or(FrameError::Value)?;
        let to = addressee(message);
        if to != identity.me() && !cfg!(ultrastate_mutant = "node_wrong_address") {
            return Err(FrameError::Addressee);
        }
        Ok(message)
    }
}

/// The kind of `message` as a number, and its fields in the order of the specification.
fn parts(message: Message) -> (u32, [i32; 5]) {
    let wide = |fields: [i8; 5]| fields.map(i32::from);
    match message.case() {
        MessageCase::NextBallot { to, b } => (1, wide([to, b, 0, 0, 0])),
        MessageCase::LastVote {
            to,
            b,
            pst,
            vbal,
            vdec,
        } => (2, wide([to, b, pst, vbal, vdec])),
        MessageCase::BeginBallot { to, b, d } => (3, wide([to, b, d, 0, 0])),
        MessageCase::Voted { to, b, pst } => (4, wide([to, b, pst, 0, 0])),
        MessageCase::Success { to, d } => (5, wide([to, d, 0, 0, 0])),
    }
}

/// The message of this kind with these fields, by the checked constructors of the core; `None` if
/// a value lies outside the specification, or a field that is not used is not 0.
fn message(kind: u32, fields: [i32; 5]) -> Option<Message> {
    match (kind, fields) {
        (1, [to, b, 0, 0, 0]) => Message::next_ballot(to, b),
        (2, [to, b, pst, vbal, vdec]) => Message::last_vote(to, b, pst, vbal, vdec),
        (3, [to, b, d, 0, 0]) => Message::begin_ballot(to, b, d),
        (4, [to, b, pst, 0, 0]) => Message::voted(to, b, pst),
        (5, [to, d, 0, 0, 0]) => Message::success(to, d),
        _ => None,
    }
}
