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
// Content:    sha256 cf30fc4a6c2b6d664d2942efe217e5ef1690707f2600e71a5fbae6e97d75c2a7

//! Every value of `Message` (ElectionNode.tla:30), and α checked over them.

use election::Message;
use ultrastate_tla::Oracle;

use crate::AlphaCheck;

/// Checks α over every value of `Message`, whose TLA+ set has 18 values.
pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {
    alpha.values(oracle, ("Message", Some("Message")), 18, &values());
}

/// Every value of `Message`, variant by variant in declaration order.
pub(super) fn values() -> Vec<Message> {
    let mut all = Vec::new();
    ask_values(&mut all);
    grant_values(&mut all);
    all
}

/// The values of `Message` tagged `Ask`.
fn ask_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Message::ask(x0, x1));
        }
    }
}

/// The values of `Message` tagged `Grant`.
fn grant_values(all: &mut Vec<Message>) {
    for x0 in -2..=3 {
        for x1 in -2..=3 {
            all.extend(Message::grant(x0, x1));
        }
    }
}
