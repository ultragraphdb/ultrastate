// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Handing an event of the specification to the program.

use super::GROUP;
use paxos_single::{Event, EventCase, LocalEvent, Message};
use synod_node::{Frame, NodeIo, SynodProgram};

/// Hands `event` to `program`, a message as its bytes; returns whether the program took it.
pub fn deliver(program: &mut SynodProgram, event: Event, io: &mut impl NodeIo) -> bool {
    match parts(event) {
        Ok(local) => program.local(local, io).is_ok(),
        Err(message) => {
            let frame = Frame::of(GROUP, message);
            program.receive(frame.bytes(), io).is_ok()
        }
    }
}

/// The local event or the message that `event` is.
fn parts(event: Event) -> Result<LocalEvent, Message> {
    let wide = i32::from;
    let local = match event.case() {
        EventCase::TryNewBallot { b } => LocalEvent::try_new_ballot(wide(b)),
        EventCase::SendNextBallot { to } => LocalEvent::send_next_ballot(wide(to)),
        EventCase::SendBeginBallot { to } => LocalEvent::send_begin_ballot(wide(to)),
        EventCase::SendSuccess { to } => LocalEvent::send_success(wide(to)),
        EventCase::StartPolling { q, d } => LocalEvent::start_polling(q, wide(d)),
        EventCase::SendLastVote => Some(LocalEvent::send_last_vote()),
        EventCase::SendVoted => Some(LocalEvent::send_voted()),
        EventCase::Succeed => Some(LocalEvent::succeed()),
        EventCase::Forget => Some(LocalEvent::forget()),
        EventCase::NextBallot { to, b } => {
            return Err(Message::next_ballot(wide(to), wide(b)).unwrap());
        }
        EventCase::LastVote {
            to,
            b,
            pst,
            vbal,
            vdec,
        } => {
            let [to, b, pst, vbal, vdec] = [to, b, pst, vbal, vdec].map(wide);
            return Err(Message::last_vote(to, b, pst, vbal, vdec).unwrap());
        }
        EventCase::BeginBallot { to, b, d } => {
            return Err(Message::begin_ballot(wide(to), wide(b), wide(d)).unwrap());
        }
        EventCase::Voted { to, b, pst } => {
            return Err(Message::voted(wide(to), wide(b), wide(pst)).unwrap());
        }
        EventCase::Success { to, d } => {
            return Err(Message::success(wide(to), wide(d)).unwrap());
        }
    };
    Ok(local.unwrap())
}

/// The name of the event in the specification.
pub fn name(event: Event) -> &'static str {
    match event.case() {
        EventCase::TryNewBallot { .. } => "TryNewBallot",
        EventCase::SendNextBallot { .. } => "SendNextBallot",
        EventCase::SendBeginBallot { .. } => "SendBeginBallot",
        EventCase::SendSuccess { .. } => "SendSuccess",
        EventCase::StartPolling { .. } => "StartPolling",
        EventCase::SendLastVote => "SendLastVote",
        EventCase::SendVoted => "SendVoted",
        EventCase::Succeed => "Succeed",
        EventCase::Forget => "Forget",
        EventCase::NextBallot { .. } => "NextBallot",
        EventCase::LastVote { .. } => "LastVote",
        EventCase::BeginBallot { .. } => "BeginBallot",
        EventCase::Voted { .. } => "Voted",
        EventCase::Success { .. } => "Success",
    }
}
