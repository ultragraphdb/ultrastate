// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 05:50:47 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 4023ec25d366, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 87f5e29f6e6201ce7adf10bdabc8c20541f0e900096487cd1a00541696332ee7

//! Every value of `Event` (SynodPriest.tla:60), and α checked over them.

use paxos_single::Event;
use ultrastate_tla::Oracle;

use super::combine::subsets;
use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 235 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 235, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    try_new_ballot_values(&mut all);
    send_next_ballot_values(&mut all);
    send_begin_ballot_values(&mut all);
    send_success_values(&mut all);
    start_polling_values(&mut all);
    send_last_vote_values(&mut all);
    send_voted_values(&mut all);
    succeed_values(&mut all);
    forget_values(&mut all);
    next_ballot_values(&mut all);
    last_vote_values(&mut all);
    begin_ballot_values(&mut all);
    voted_values(&mut all);
    success_values(&mut all);
    all
}

/// The values of `Event` tagged `TryNewBallot`.
fn try_new_ballot_values(all: &mut Vec<Event>) {
    for x0 in 0..=1 {
        all.push(Event::TryNewBallot { b: x0 });
    }
}

/// The values of `Event` tagged `SendNextBallot`.
fn send_next_ballot_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        all.push(Event::SendNextBallot { to: x0 });
    }
}

/// The values of `Event` tagged `SendBeginBallot`.
fn send_begin_ballot_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        all.push(Event::SendBeginBallot { to: x0 });
    }
}

/// The values of `Event` tagged `SendSuccess`.
fn send_success_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        all.push(Event::SendSuccess { to: x0 });
    }
}

/// The values of `Event` tagged `StartPolling`.
fn start_polling_values(all: &mut Vec<Event>) {
    for x0 in subsets(0..=2) {
        for x1 in 0..=1 {
            all.push(Event::StartPolling { q: x0, d: x1 });
        }
    }
}

/// The values of `Event` tagged `SendLastVote`.
fn send_last_vote_values(all: &mut Vec<Event>) {
    all.push(Event::SendLastVote);
}

/// The values of `Event` tagged `SendVoted`.
fn send_voted_values(all: &mut Vec<Event>) {
    all.push(Event::SendVoted);
}

/// The values of `Event` tagged `Succeed`.
fn succeed_values(all: &mut Vec<Event>) {
    all.push(Event::Succeed);
}

/// The values of `Event` tagged `Forget`.
fn forget_values(all: &mut Vec<Event>) {
    all.push(Event::Forget);
}

/// The values of `Event` tagged `NextBallot`.
fn next_ballot_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            all.push(Event::NextBallot { to: x0, b: x1 });
        }
    }
}

/// The values of `Event` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=2 {
                for x3 in -1..=1 {
                    for x4 in -1..=1 {
                        all.push(Event::LastVote {
                            to: x0,
                            b: x1,
                            pst: x2,
                            vbal: x3,
                            vdec: x4,
                        });
                    }
                }
            }
        }
    }
}

/// The values of `Event` tagged `BeginBallot`.
fn begin_ballot_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=1 {
                all.push(Event::BeginBallot {
                    to: x0,
                    b: x1,
                    d: x2,
                });
            }
        }
    }
}

/// The values of `Event` tagged `Voted`.
fn voted_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=2 {
                all.push(Event::Voted {
                    to: x0,
                    b: x1,
                    pst: x2,
                });
            }
        }
    }
}

/// The values of `Event` tagged `Success`.
fn success_values(all: &mut Vec<Event>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            all.push(Event::Success { to: x0, d: x1 });
        }
    }
}
