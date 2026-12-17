// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 6165308b0e179fec80e4b165f239c0ae06dd3297204db10e2629439e28fa8343

//! Every value of `Event` (RaftReads.tla:47), and α checked over them.

use raft_reads::Event;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 78 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 78, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    raft_values(&mut all);
    ask_values(&mut all);
    restart_values(&mut all);
    check_values(&mut all);
    answer_values(&mut all);
    all
}

/// The values of `Event` tagged `Raft`.
fn raft_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            all.extend(Event::raft(x0, x1));
        }
    }
}

/// The values of `Event` tagged `Ask`.
fn ask_values(all: &mut Vec<Event>) {
    all.push(Event::ask());
}

/// The values of `Event` tagged `Restart`.
fn restart_values(all: &mut Vec<Event>) {
    all.push(Event::restart());
}

/// The values of `Event` tagged `Check`.
fn check_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in -1..=3 {
                for x3 in -1..=3 {
                    all.extend(Event::check(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Event` tagged `Answer`.
fn answer_values(all: &mut Vec<Event>) {
    for x0 in -1..=3 {
        for x1 in -1..=3 {
            for x2 in -1..=3 {
                for x3 in -1..=3 {
                    all.extend(Event::answer(x0, x1, x2, x3));
                }
            }
        }
    }
}
