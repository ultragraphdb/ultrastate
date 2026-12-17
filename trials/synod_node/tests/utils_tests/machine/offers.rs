// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the program must not take, tried on copies of it.

use crate::utils_tests::{deliver::deliver, StillIo, GROUP};
use paxos_single::{Event, Message};
use synod_node::{addressee, Frame, ReceiveError, SynodProgram, FRAME};

/// Whether the program, busy with a store, takes any of `events` or does anything because of it.
pub fn takes_any(program: &SynodProgram, events: &[Event]) -> bool {
    events.iter().any(|event| {
        let mut io = StillIo::new();
        deliver(&mut program.clone(), *event, &mut io) || io.is_touched()
    })
}

/// Whether the program `me`, at rest, reacts to any bytes that are no message for it: one altered, one
/// of an older group, one too short, or one for another node. Tried with every message there is.
pub fn reacts_to_bad_bytes(program: &SynodProgram, me: i32) -> bool {
    (0..Message::COUNT)
        .filter_map(Message::from_index)
        .flat_map(|message| bad(message, me))
        .any(|bytes| {
            let mut io = StillIo::new();
            let mut copy = program.clone();
            let end = copy.receive(&bytes, &mut io);
            !matches!(end, Err(ReceiveError::Frame(_))) || io.is_touched() || copy != *program
        })
}

fn bad(message: Message, me: i32) -> Vec<Vec<u8>> {
    let good = Frame::of(GROUP, message).bytes().to_vec();
    if addressee(message) != me {
        return vec![good];
    }
    let mut altered = good.clone();
    altered[0] ^= 1;
    let older = Frame::of(GROUP - 1, message).bytes().to_vec();
    vec![altered, older, good[..FRAME - 1].to_vec()]
}
