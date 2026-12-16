// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:54:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 f1b297c094aae60faa23cc7ba2b18033f166e6b0fd63e805ba15fbd2d2ba6aad
// Commit:     d7e03d915223 (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 fd49184f210cd08004220a84d85b9373f541b77582f5664e3d9fd5e45b7dfc42

//! Every value of `Message` (ParliamentLegislator.tla:61), and α checked over them.

use paxos_multi::Message;
use ultrastate_tla::Oracle;

use super::combine::{arrays, subsets};
use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 13380 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 13380, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    next_ballot_values(&mut all);
    last_vote_values(&mut all);
    begin_ballot_values(&mut all);
    voted_values(&mut all);
    success_values(&mut all);
    all
}

/// The values of `Message` tagged `NextBallot`.
fn next_ballot_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Message::next_ballot(x0, x1, x2));
            }
        }
    }
}

/// The values of `Message` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in arrays::<_, 2>(super::vote::values()) {
                    for x4 in arrays::<_, 2>(-1..=1) {
                        all.extend(Message::last_vote(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Message` tagged `BeginBallot`.
fn begin_ballot_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in subsets(0..=2) {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
                        all.extend(Message::begin_ballot(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Message` tagged `Voted`.
fn voted_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    all.extend(Message::voted(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Message` tagged `Success`.
fn success_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Message::success(x0, x1, x2));
            }
        }
    }
}
