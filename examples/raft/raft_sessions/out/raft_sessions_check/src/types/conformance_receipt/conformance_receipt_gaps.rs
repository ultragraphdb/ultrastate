// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 baab985ed8c1997f77311eed20fd613fb2358e948457a44c4086d5a229bdb2c5

//! What a receipt does not claim: the gaps the checks leave, and what they assume.

use std::fmt;

use super::conformance_receipt_display::names;
use super::ConformanceReceipt;
use crate::utils::sources::thousands;

impl ConformanceReceipt {
    /// The section "Not claimed".
    pub(super) fn not_claimed(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## Not claimed\n")?;
        let mut gaps =
            vec!["Anything outside the bounds: the model's constants at other values.".to_owned()];
        if self.replaced {
            gaps.push(
                "`NodeOut` as the specification writes it, for `tla-rs`: the configuration \
                 replaces it, and `tla-rs` checked the replacement. The outbox's capacity comes \
                 from the specification's `NodeOut`, and the obligations check every step's \
                 outbox against it."
                    .to_owned(),
            );
        }
        gaps.extend(self.model_gaps());
        gaps.push(
            "The analyses of the fields each arm reads, of the specification in `ultrastate_tla` \
             and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on \
             every pair* rests on them. The read-set checks test both on random nodes."
                .to_owned(),
        );
        let distinct = thousands(self.model_check.distinct().unwrap_or(0));
        gaps.push(format!(
            "Fingerprints are assumed not to collide on both sides at once: the exploration \
             tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on \
             one side drops a reachable state there, which the equal counts of {distinct} states \
             on each side rule out."
        ));
        gaps.push(
            "No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold \
             by construction, through the generator and the core's attributes and lints, which \
             the build checks, not this run."
                .to_owned(),
        );
        gaps.push(
            "`tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate \
             (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run."
                .to_owned(),
        );
        gaps.push(match &self.control {
            Some(_) => "That the checks catch bugs other than the control's.".to_owned(),
            None => "That the checks catch a bug: no control was run.".to_owned(),
        });
        for gap in gaps {
            writeln!(f, "- {gap}")?;
        }
        writeln!(f)
    }

    /// The gaps of `tla-rs`'s model check and of α.
    fn model_gaps(&self) -> Vec<String> {
        let c = &self.model_check;
        let mut gaps = vec![if c.temporal_properties().is_empty() {
            "Liveness: no property of the model has a temporal part beyond its state predicates \
             and actions."
                .to_owned()
        } else {
            format!(
                "The temporal parts of {} for the generated cluster: `tla-rs` checks them on the \
                 specification only.",
                names(c.temporal_properties())
            )
        }];
        if !c.checks_deadlock() {
            gaps.push("Freedom from deadlock: the model does not check it.".to_owned());
        }
        gaps.push("A proof: this run checks no TLAPS proof.".to_owned());
        let skipped = self.alpha.alpha().map(|a| a.skipped()).unwrap_or_default();
        if !skipped.is_empty() {
            let types: Vec<String> = (skipped.iter())
                .map(|(name, reason)| format!("`{name}` ({reason})"))
                .collect();
            gaps.push(format!(
                "α one-to-one on values no reachable state holds of the types not enumerated: \
                 {}.",
                types.join(", ")
            ));
        }
        gaps
    }
}
