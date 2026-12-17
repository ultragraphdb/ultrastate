// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `SynodProgram`.

use crate::utils_tests::{identity, settle, Crash, Happened, SimNodeIo};
use longshore_common::sim::PlacedFault;
use paxos_single::{init_node, LocalEvent, Message, PRIEST};
use synod_node::{
    Busy, DiskOp, Finished, Frame, FrameError, Place, ReceiveError, Status, SynodProgram,
};

/// Node `me`, started for the first time.
fn started(me: i32) -> (SynodProgram, SimNodeIo) {
    let mut io = SimNodeIo::new(0, 512, true);
    let mut program = SynodProgram::create(identity(me), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Made);
    io.crash(Crash::Power);
    program = SynodProgram::start(identity(me), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Ready);
    let _creation: Vec<Happened> = io.happened();
    (program, io)
}

fn frame(message: Option<Message>) -> Vec<u8> {
    Frame::of(7, message.unwrap()).bytes().to_vec()
}

fn local(program: &mut SynodProgram, io: &mut SimNodeIo, event: Option<LocalEvent>) -> Status {
    program.local(event.unwrap(), io).unwrap();
    settle(program, io)
}

fn left(happened: Vec<Happened>) -> Vec<Happened> {
    let gone = |h: &Happened| matches!(h, Happened::Sent(..) | Happened::Told(_));
    happened.into_iter().filter(gone).collect()
}

#[test]
fn making_the_store_takes_no_step() {
    let mut io = SimNodeIo::new(0, 512, true);
    let mut program = SynodProgram::create(identity(0), &mut io);
    let event = LocalEvent::try_new_ballot(0).unwrap();
    assert_eq!(program.local(event, &mut io), Err(Busy));
    assert_eq!(settle(&mut program, &mut io), Status::Made);
    assert_eq!(program.local(event, &mut io), Err(Busy));
    assert_eq!(program.node(), None);
    assert_eq!(left(io.happened()), []);
}

#[test]
fn a_node_begins_at_init_node() {
    for me in PRIEST {
        let (program, _) = started(me);
        assert_eq!(program.node(), Some(&init_node(me)));
    }
}

#[test]
fn a_start_without_a_store_is_refused() {
    let mut io = SimNodeIo::new(0, 512, true);
    let mut program = SynodProgram::start(identity(0), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Refused);
    let event = LocalEvent::try_new_ballot(0).unwrap();
    assert_eq!(program.local(event, &mut io), Err(Busy));
}

#[test]
fn no_event_is_taken_while_a_store_is_under_way() {
    let (mut program, mut io) = started(0);
    program
        .local(LocalEvent::try_new_ballot(0).unwrap(), &mut io)
        .unwrap();
    let mut refused = 0;
    let bytes = frame(Message::next_ballot(0, 1));
    while program.receive(&bytes, &mut io) == Err(ReceiveError::Busy) {
        refused += 1;
        assert_eq!(
            program.node().unwrap().next_bal(),
            -1,
            "the message was not taken"
        );
    }
    // One call for each of the seven operations, but the last finds the store finished.
    assert_eq!(refused, 6);
    assert_eq!(
        program.node().unwrap().next_bal(),
        1,
        "offered again, it was"
    );
    assert_eq!(left(io.happened()), []);
}

#[test]
fn a_step_that_changes_no_stored_field_sends_at_once() {
    let (mut program, mut io) = started(0);
    let _status: Status = local(&mut program, &mut io, LocalEvent::try_new_ballot(0));
    let _stored: Vec<Happened> = io.happened();
    program
        .local(LocalEvent::send_next_ballot(2).unwrap(), &mut io)
        .unwrap();
    let sent = Happened::Sent(2, frame(Message::next_ballot(2, 0)));
    assert_eq!(io.happened(), [sent], "and the disk does nothing");
}

#[test]
fn a_decree_is_told_only_once_both_copies_were_read_back() {
    let (mut program, mut io) = started(1);
    program
        .receive(&frame(Message::success(1, 1)), &mut io)
        .unwrap();
    assert_eq!(settle(&mut program, &mut io), Status::Ready);
    let happened = io.happened();
    let last = Happened::Finished(DiskOp::Read(Place::First), Finished::Done);
    assert_eq!(happened[happened.len() - 2..], [last, Happened::Told(1)]);

    let again = local(&mut program, &mut io, Some(LocalEvent::send_voted()));
    assert_eq!(
        (again, io.happened()),
        (Status::Ready, vec![]),
        "it is told once"
    );
}

/// The caller need not call `poll`: an event that finds the store finished first lets out what
/// waited for it.
#[test]
fn an_event_does_not_swallow_the_decree_that_waited() {
    let (mut program, mut io) = started(1);
    program
        .receive(&frame(Message::success(1, 0)), &mut io)
        .unwrap();
    let event = LocalEvent::send_success(2).unwrap();
    let calls = (0..100).take_while(|_| program.local(event, &mut io).is_err());
    assert!(calls.count() > 0);
    let sent = Happened::Sent(2, frame(Message::success(2, 0)));
    assert_eq!(left(io.happened()), [Happened::Told(0), sent]);
}

#[test]
fn after_a_crash_the_decree_is_told_again() {
    for crash in [Crash::Process, Crash::Power] {
        let (mut program, mut io) = started(1);
        program
            .receive(&frame(Message::success(1, 1)), &mut io)
            .unwrap();
        assert_eq!(settle(&mut program, &mut io), Status::Ready);
        let before = *program.node().unwrap();
        let _told: Vec<Happened> = io.happened();
        io.crash(crash);
        program = SynodProgram::start(identity(1), &mut io);
        assert_eq!(settle(&mut program, &mut io), Status::Ready);
        assert_eq!(program.node(), Some(&before));
        assert_eq!(left(io.happened()), [Happened::Told(1)]);
    }
}

#[test]
fn bytes_that_are_no_message_for_this_node_change_nothing() {
    let (mut program, mut io) = started(1);
    let before = program.clone();
    let good = frame(Message::next_ballot(1, 1));
    let mut altered = good.clone();
    altered[21] ^= 1;
    let old_group = Frame::of(6, Message::next_ballot(1, 1).unwrap());
    let cases = [
        (altered, FrameError::Checksum),
        (old_group.bytes().to_vec(), FrameError::Group),
        (frame(Message::next_ballot(2, 1)), FrameError::Addressee),
        (good[..good.len() - 1].to_vec(), FrameError::Length),
    ];
    for (bytes, error) in cases {
        let end = program.receive(&bytes, &mut io);
        assert_eq!(end, Err(ReceiveError::Frame(error)));
        assert_eq!(program, before);
    }
    assert_eq!(io.happened(), []);
    assert_eq!(program.receive(&good, &mut io), Ok(()));
}

#[test]
fn a_failed_store_stops_the_program_and_a_new_start_goes_on() {
    let (mut program, mut io) = started(1);
    io.place_fault(2, PlacedFault::Fail);
    program
        .receive(&frame(Message::success(1, 1)), &mut io)
        .unwrap();
    assert_eq!(settle(&mut program, &mut io), Status::Stopped);
    let event = LocalEvent::send_success(0).unwrap();
    assert_eq!(program.local(event, &mut io), Err(Busy));
    assert_eq!(left(io.happened()), []);
    io.crash(Crash::Process);
    program = SynodProgram::start(identity(1), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Ready);
}

/// Three programs, each with its own disk, decide a decree. Every message goes through its bytes.
#[test]
fn three_programs_decide() {
    let mut group: Vec<(SynodProgram, SimNodeIo)> = PRIEST.map(started).into();
    let mut told = [None; 3];
    let everyone = |event: fn(i32) -> Option<LocalEvent>| PRIEST.map(|to| (0, event(to).unwrap()));
    let each = |event: LocalEvent| PRIEST.map(|me| (usize::try_from(me).unwrap(), event));
    let rounds: [Vec<(usize, LocalEvent)>; 8] = [
        vec![(0, LocalEvent::try_new_ballot(0).unwrap())],
        everyone(LocalEvent::send_next_ballot).into(),
        each(LocalEvent::send_last_vote()).into(),
        vec![(0, LocalEvent::start_polling(0b011, 1).unwrap())],
        everyone(LocalEvent::send_begin_ballot).into(),
        each(LocalEvent::send_voted()).into(),
        vec![(0, LocalEvent::succeed())],
        everyone(LocalEvent::send_success).into(),
    ];
    for round in rounds {
        for (me, event) in round {
            let (program, io) = &mut group[me];
            assert_eq!(local(program, io, Some(event)), Status::Ready);
        }
        let happened: Vec<Vec<Happened>> = group.iter_mut().map(|(_, io)| io.happened()).collect();
        for (me, what) in happened.into_iter().enumerate() {
            for one in what {
                match one {
                    Happened::Sent(to, bytes) => {
                        let (program, io) = &mut group[usize::try_from(to).unwrap()];
                        program.receive(&bytes, io).unwrap();
                        assert_eq!(settle(program, io), Status::Ready);
                    }
                    Happened::Told(decree) => told[me] = Some(decree),
                    Happened::Started(_) | Happened::Finished(..) => {}
                }
            }
        }
    }
    for (me, (_, io)) in group.iter_mut().enumerate() {
        if let Some(Happened::Told(decree)) = left(io.happened()).pop() {
            told[me] = Some(decree);
        }
    }
    assert_eq!(told, [Some(1); 3]);
}
