// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:46:02 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 c0586b6a8f07818bd9771556e33c84428f735318b93c937328a77263ac042943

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
    for x0 in -2..=3 {
        all.extend(Event::try_new_ballot(x0));
    }
}

/// The values of `Event` tagged `SendNextBallot`.
fn send_next_ballot_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::send_next_ballot(x0));
    }
}

/// The values of `Event` tagged `SendBeginBallot`.
fn send_begin_ballot_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::send_begin_ballot(x0));
    }
}

/// The values of `Event` tagged `SendSuccess`.
fn send_success_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::send_success(x0));
    }
}

/// The values of `Event` tagged `StartPolling`.
fn start_polling_values(all: &mut Vec<Event>) {
    for x0 in subsets(0..=2) {
        for x1 in -2..=3 {
            all.extend(Event::start_polling(x0, x1));
        }
    }
}

/// The values of `Event` tagged `SendLastVote`.
fn send_last_vote_values(all: &mut Vec<Event>) {
    all.push(Event::send_last_vote());
}

/// The values of `Event` tagged `SendVoted`.
fn send_voted_values(all: &mut Vec<Event>) {
    all.push(Event::send_voted());
}

/// The values of `Event` tagged `Succeed`.
fn succeed_values(all: &mut Vec<Event>) {
    all.push(Event::succeed());
}

/// The values of `Event` tagged `Forget`.
fn forget_values(all: &mut Vec<Event>) {
    all.push(Event::forget());
}

/// The values of `Event` tagged `NextBallot`.
fn next_ballot_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::next_ballot(x0, x1));
        }
    }
}

/// The values of `Event` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
                        all.extend(Event::last_vote(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Event` tagged `BeginBallot`.
fn begin_ballot_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::begin_ballot(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `Voted`.
fn voted_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::voted(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `Success`.
fn success_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::success(x0, x1));
        }
    }
}
