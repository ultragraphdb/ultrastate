// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 879f28a60344737770a6fb66af4136271337c74ba55ab740ebacd0805640b14d

//! Every value of `Event` (ElectionNode.tla:32), and α checked over them.

use election::Event;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 23 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 23, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    campaign_values(&mut all);
    win_values(&mut all);
    crash_values(&mut all);
    ask_values(&mut all);
    grant_values(&mut all);
    all
}

/// The values of `Event` tagged `Campaign`.
fn campaign_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::campaign(x0));
    }
}

/// The values of `Event` tagged `Win`.
fn win_values(all: &mut Vec<Event>) {
    all.push(Event::win());
}

/// The values of `Event` tagged `Crash`.
fn crash_values(all: &mut Vec<Event>) {
    all.push(Event::crash());
}

/// The values of `Event` tagged `Ask`.
fn ask_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::ask(x0, x1));
        }
    }
}

/// The values of `Event` tagged `Grant`.
fn grant_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Event::grant(x0, x1));
        }
    }
}
