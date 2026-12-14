// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 04:36:43 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 4023ec25d366, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 99a6c7894ac658cf850f469846861bf8ea2862f71ec33f5169b45b606010dca5

//! Every value of `Message` (SynodPriest.tla:46), and α checked over them.

use paxos_single::Message;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 204 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 204, &values());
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
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            all.push(Message::NextBallot { to: x0, b: x1 });
        }
    }
}

/// The values of `Message` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Message>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=2 {
                for x3 in -1..=1 {
                    for x4 in -1..=1 {
                        all.push(Message::LastVote {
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

/// The values of `Message` tagged `BeginBallot`.
fn begin_ballot_values(all: &mut Vec<Message>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=1 {
                all.push(Message::BeginBallot {
                    to: x0,
                    b: x1,
                    d: x2,
                });
            }
        }
    }
}

/// The values of `Message` tagged `Voted`.
fn voted_values(all: &mut Vec<Message>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            for x2 in 0..=2 {
                all.push(Message::Voted {
                    to: x0,
                    b: x1,
                    pst: x2,
                });
            }
        }
    }
}

/// The values of `Message` tagged `Success`.
fn success_values(all: &mut Vec<Message>) {
    for x0 in 0..=2 {
        for x1 in 0..=1 {
            all.push(Message::Success { to: x0, d: x1 });
        }
    }
}
