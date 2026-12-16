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
// Content:    sha256 aae0d36f9e3b48167d62bbeab917cfdec4ae31caee1b2109717eb613516e2925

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
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Message::next_ballot(x0, x1));
        }
    }
}

/// The values of `Message` tagged `LastVote`.
fn last_vote_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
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
            for x2 in -2..=3 {
                all.extend(Message::begin_ballot(x0, x1, x2));
            }
        }
    }
}

/// The values of `Message` tagged `Voted`.
fn voted_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Message::voted(x0, x1, x2));
            }
        }
    }
}

/// The values of `Message` tagged `Success`.
fn success_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Message::success(x0, x1));
        }
    }
}
