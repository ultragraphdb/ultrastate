// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 5b2b522e28ee90f84e8343b707b32a558ef98d293e3b32969704644f6a6a323e

//! Every value of `Event` (ParliamentLegislator.tla:76), and α checked over them.

use paxos_multi::Event;
use ultrastate_tla::Oracle;

use super::combine::{arrays, subsets};
use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 13387 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 13387, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    try_new_ballot_values(&mut all);
    propose_values(&mut all);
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

/// The values of `Event` tagged `Propose`.
fn propose_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::propose(x0, x1));
        }
    }
}

/// The values of `Event` tagged `Forget`.
fn forget_values(all: &mut Vec<Event>) {
    all.push(Event::forget());
}

/// The values of `Event` tagged `NextBallot`.
fn next_ballot_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::next_ballot(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in arrays::<_, 2>(super::vote::values()) {
                    for x4 in arrays::<_, 2>(-1..=1) {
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
            for x2 in subsets(0..=2) {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
                        all.extend(Event::begin_ballot(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Event` tagged `Voted`.
fn voted_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    all.extend(Event::voted(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Event` tagged `Success`.
fn success_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::success(x0, x1, x2));
            }
        }
    }
}
