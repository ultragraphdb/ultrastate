// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Frame`.

use crate::utils_tests::seal;
use paxos_single::{Message, PRIEST};
use synod_node::{addressee, Frame, FrameError, Identity, FRAME};

const GROUP: u64 = 7;

fn messages() -> impl Iterator<Item = Message> {
    (0..Message::COUNT).filter_map(Message::from_index)
}

fn node(me: i32) -> Identity {
    Identity::new(GROUP, me).unwrap()
}

/// A frame of this kind with these fields, its checksum right.
fn forged(kind: u32, fields: [i32; 5]) -> [u8; FRAME] {
    let mut bytes = [0; FRAME];
    bytes[8..16].copy_from_slice(&GROUP.to_le_bytes());
    bytes[16..20].copy_from_slice(&kind.to_le_bytes());
    for (place, field) in bytes[20..].as_chunks_mut().0.iter_mut().zip(fields) {
        *place = field.to_le_bytes();
    }
    seal(&mut bytes);
    bytes
}

#[test]
fn every_message_comes_back_at_its_addressee_and_nowhere_else() {
    assert_eq!(messages().count(), Message::COUNT);
    for message in messages() {
        let frame = Frame::of(GROUP, message);
        for me in PRIEST {
            let read = Frame::read(frame.bytes(), &node(me));
            if me == addressee(message) {
                assert_eq!(read, Ok(message));
            } else {
                assert_eq!(read, Err(FrameError::Addressee));
            }
        }
    }
}

#[test]
fn no_altered_bit_passes() {
    for message in messages() {
        let frame = Frame::of(GROUP, message);
        let identity = node(addressee(message));
        for bit in 0..FRAME * 8 {
            let mut bytes = *frame.bytes();
            bytes[bit / 8] ^= 1 << (bit % 8);
            assert_eq!(Frame::read(&bytes, &identity), Err(FrameError::Checksum));
        }
    }
}

#[test]
fn no_other_length_passes() {
    let message = Message::next_ballot(1, 0).unwrap();
    let mut bytes = Frame::of(GROUP, message).bytes().to_vec();
    bytes.resize(2 * FRAME, 0);
    for length in (0..=bytes.len()).filter(|n| *n != FRAME) {
        let read = Frame::read(&bytes[..length], &node(1));
        assert_eq!(read, Err(FrameError::Length), "{length} bytes");
    }
}

#[test]
fn a_message_of_another_group_is_refused() {
    let message = Message::success(2, 1).unwrap();
    for group in [0, GROUP - 1, GROUP + 1, u64::MAX] {
        let frame = Frame::of(group, message);
        assert_eq!(Frame::read(frame.bytes(), &node(2)), Err(FrameError::Group));
    }
}

#[test]
fn values_outside_the_specification_are_refused() {
    // The forgery itself is sound.
    let sound = Frame::read(&forged(1, [1, 0, 0, 0, 0]), &node(1));
    assert_eq!(sound, Ok(Message::next_ballot(1, 0).unwrap()));
    for (kind, fields) in [
        (0, [1, 0, 0, 0, 0]),
        (6, [1, 0, 0, 0, 0]),
        (1, [1, 2, 0, 0, 0]),
        (1, [1, 0, 0, 0, 1]),
        (1, [3, 0, 0, 0, 0]),
        (2, [1, 0, 0, -2, 0]),
        (3, [1, 0, -1, 0, 0]),
        (4, [1, 0, 3, 0, 0]),
        (5, [1, 2, 0, 0, 0]),
    ] {
        let read = Frame::read(&forged(kind, fields), &node(1));
        assert_eq!(read, Err(FrameError::Value), "{kind} {fields:?}");
    }
}
