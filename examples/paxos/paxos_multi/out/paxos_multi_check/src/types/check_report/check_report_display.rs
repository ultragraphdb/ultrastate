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
// Content:    sha256 16ca4b22ebe964ad788d9b01c0c8b760d8bf11090f5c84ca0b635f8b38ddd0b5

//! The lines of a `CheckReport`: one `name: value` per line, in a fixed order.

use std::fmt;
use std::time::Duration;

use ultrastate_sweep::Receipt;

use crate::{AlphaCheck, CheckReport, ObligationSteps};

impl fmt::Display for CheckReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "mode: {}", self.mode.name())?;
        if let Some(model) = &self.model {
            writeln!(f, "model: {model}")?;
        }
        if let Some(r) = &self.receipt {
            self.explored(f, r)?;
        }
        if let Some((applied, checked)) = self.pairs {
            writeln!(f, "pairs applied: {applied}")?;
            writeln!(f, "pairs checked: {checked}")?;
        }
        if let Some(actions) = self.observed {
            writeln!(f, "actions observed: {actions}")?;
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
        if let Some((steps, elapsed)) = &self.obligations {
            writeln!(f, "threads: {}", self.threads)?;
            obligations(f, steps, *elapsed)?;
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

/// The lines of `steps`, a run of step agreement on the obligations' pairs that took `elapsed`:
/// the pairs admitted, of each kind, checked and agreeing, an `arm` line per arm, and the time.
fn obligations(
    f: &mut fmt::Formatter<'_>,
    steps: &ObligationSteps,
    elapsed: Duration,
) -> fmt::Result {
    let arms = steps.arms();
    writeln!(f, "pairs admitted: {}", steps.admitted())?;
    writeln!(
        f,
        "pairs exact: {}",
        arms.iter().map(|a| a.exact()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs refilled: {}",
        arms.iter().map(|a| a.refilled()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs represented: {}",
        arms.iter().map(|a| a.represented()).sum::<u64>()
    )?;
    writeln!(
        f,
        "pairs abstracted: {}",
        arms.iter().map(|a| a.abstracted()).sum::<u128>()
    )?;
    writeln!(
        f,
        "pairs sampled: {}",
        arms.iter().map(|a| a.sampled()).sum::<u64>()
    )?;
    writeln!(f, "pairs checked: {}", steps.checked())?;
    writeln!(f, "pairs agreeing: {}", steps.agreeing())?;
    writeln!(
        f,
        "pairs of every class: {}",
        steps.classes().iter().sum::<u64>()
    )?;
    for reads in steps.reads().arms() {
        let fields: Vec<&str> = reads.fields().iter().map(String::as_str).collect();
        writeln!(f, "reads {}: {}", reads.tag(), fields.join(", "))?;
    }
    for a in arms {
        writeln!(
            f,
            "arm {}: exact {}, refilled {}, represented {}, abstracted {}, sampled {}",
            a.tag(),
            a.exact(),
            a.refilled(),
            a.represented(),
            a.abstracted(),
            a.sampled()
        )?;
    }
    writeln!(f, "seconds: {:.3}", elapsed.as_secs_f64())
}
