// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:22 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 ff7229f8e6daf72fc88fdf6ebb5d727540b24947061873f0e9353310b5624aa4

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
        gaps.push("The definition that `Ballot <-[Voting] MCBallot` replaces, as the specification writes it: `tla-rs` follows the configuration's replacement. Only claims that `tla-rs` alone checks may read the definition; the generated core does not.".to_owned());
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
