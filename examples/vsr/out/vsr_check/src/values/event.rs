// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 1986fd830aee518730f975593326fd0eeefbc19e8d1a7df974b1bd418af3bdf2

//! Every value of `Event` (VsrReplica.tla:86), and α checked over them.

use ultrastate_tla::Oracle;
use vsr::Event;

use crate::AlphaCheck;

/// Checks α over every value of `Event`, whose TLA+ set has 501 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Event", Some("Event")), 501, &values());
}

/// Every value of `Event`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Event> {
    let mut all = Vec::new();
    client_request_values(&mut all);
    timeout_values(&mut all);
    send_commit_values(&mut all);
    send_do_view_change_values(&mut all);
    crash_values(&mut all);
    prepare_values(&mut all);
    prepare_ok_values(&mut all);
    commit_values(&mut all);
    start_view_change_values(&mut all);
    do_view_change_values(&mut all);
    start_view_values(&mut all);
    recovery_values(&mut all);
    recovery_response_values(&mut all);
    all
}

/// The values of `Event` tagged `ClientRequest`.
fn client_request_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        all.extend(Event::client_request(x0));
    }
}

/// The values of `Event` tagged `Timeout`.
fn timeout_values(all: &mut Vec<Event>) {
    all.push(Event::timeout());
}

/// The values of `Event` tagged `SendCommit`.
fn send_commit_values(all: &mut Vec<Event>) {
    all.push(Event::send_commit());
}

/// The values of `Event` tagged `SendDoViewChange`.
fn send_do_view_change_values(all: &mut Vec<Event>) {
    all.push(Event::send_do_view_change());
}

/// The values of `Event` tagged `Crash`.
fn crash_values(all: &mut Vec<Event>) {
    all.push(Event::crash());
}

/// The values of `Event` tagged `Prepare`.
fn prepare_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
                        all.extend(Event::prepare(x0, x1, x2, x3, x4));
                    }
                }
            }
        }
    }
}

/// The values of `Event` tagged `PrepareOk`.
fn prepare_ok_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in -2..=3 {
                    all.extend(Event::prepare_ok(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Event` tagged `Commit`.
fn commit_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::commit(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `StartViewChange`.
fn start_view_change_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::start_view_change(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `DoViewChange`.
fn do_view_change_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in super::int_seq1::values() {
                for x3 in -2..=3 {
                    for x4 in -2..=3 {
                        for x5 in -2..=3 {
                            all.extend(Event::do_view_change(x0, x1, x2, x3, x4, x5));
                        }
                    }
                }
            }
        }
    }
}

/// The values of `Event` tagged `StartView`.
fn start_view_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in super::int_seq1::values() {
                for x3 in -2..=3 {
                    all.extend(Event::start_view(x0, x1, x2, x3));
                }
            }
        }
    }
}

/// The values of `Event` tagged `Recovery`.
fn recovery_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                all.extend(Event::recovery(x0, x1, x2));
            }
        }
    }
}

/// The values of `Event` tagged `RecoveryResponse`.
fn recovery_response_values(all: &mut Vec<Event>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            for x2 in -2..=3 {
                for x3 in super::int_seq1::values() {
                    for x4 in -2..=3 {
                        for x5 in -2..=3 {
                            all.extend(Event::recovery_response(x0, x1, x2, x3, x4, x5));
                        }
                    }
                }
            }
        }
    }
}
