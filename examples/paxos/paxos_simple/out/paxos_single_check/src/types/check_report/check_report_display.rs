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
// Content:    sha256 e5372531e140bfa71aa1ed18b53a709dc27a0eabc55faf9cae3525ed6cef5752

//! The lines of a `CheckReport`: one `name: value` per line, in a fixed order.

use std::fmt;
use std::time::Duration;

use ultrastate_sweep::Receipt;

use crate::{AlphaCheck, CheckReport};

impl fmt::Display for CheckReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "mode: {}", self.mode.name())?;
        if let Some(r) = &self.receipt {
            self.explored(f, r)?;
        }
        if let Some((applied, checked)) = self.pairs {
            writeln!(f, "pairs applied: {applied}")?;
            writeln!(f, "pairs checked: {checked}")?;
        }
        if let Some(e) = self.edges {
            writeln!(f, "states compared: {}", e.states())?;
            writeln!(f, "edges generated: {}", e.generated())?;
            writeln!(f, "edges generated distinct: {}", e.generated_distinct())?;
            writeln!(f, "edges tla-rs: {}", e.spec())?;
            writeln!(f, "edges tla-rs distinct: {}", e.spec_distinct())?;
        }
        if let Some((check, elapsed)) = &self.alpha {
            alpha(f, check, *elapsed)?;
        }
        for failure in &self.failures {
            writeln!(f, "failure: {}", failure.replace('\n', "\n  "))?;
        }
        let verdict = if self.passes() { "pass" } else { "fail" };
        write!(f, "verdict: {verdict}")
    }
}

impl CheckReport {
    /// The lines of the exploration, whose counts are `r`.
    fn explored(&self, f: &mut fmt::Formatter<'_>, r: &Receipt) -> fmt::Result {
        writeln!(f, "threads: {}", self.threads)?;
        match self.max_states {
            Some(max) => writeln!(f, "max states: {max}")?,
            None => writeln!(f, "max states: none")?,
        }
        writeln!(f, "ended: {}", self.ended.as_deref().unwrap_or("-"))?;
        writeln!(f, "states: {}", r.states())?;
        writeln!(f, "events: {}", r.events())?;
        writeln!(f, "steps: {}", r.steps())?;
        writeln!(f, "depth: {}", r.depth())?;
        writeln!(f, "seconds: {:.3}", r.elapsed().as_secs_f64())?;
        if self.violated.is_empty() {
            writeln!(f, "violated: none")
        } else {
            writeln!(f, "violated: {}", self.violated.join(", "))
        }
    }
}

/// The lines of `check`, a run of α that took `elapsed`: the node ids compared with `InitNode`,
/// a `type` line per type enumerated, a `skipped` line per type not, and the time.
fn alpha(f: &mut fmt::Formatter<'_>, check: &AlphaCheck, elapsed: Duration) -> fmt::Result {
    writeln!(f, "init nodes: {}", check.init_nodes_compared())?;
    for count in check.counts() {
        writeln!(f, "type {count}")?;
    }
    for (name, reason) in check.skipped() {
        writeln!(f, "skipped {name}: {reason}")?;
    }
    writeln!(f, "seconds: {:.3}", elapsed.as_secs_f64())
}
