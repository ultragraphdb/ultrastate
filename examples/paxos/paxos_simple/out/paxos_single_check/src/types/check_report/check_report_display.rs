// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 f6df3e54f8e19ab3cb20407bf43b1d312887277b4a93d82ce81d13893f9a178f

//! The lines of a `CheckReport`: one `name: value` per line, in a fixed order.

use std::fmt;

use crate::CheckReport;

impl fmt::Display for CheckReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let r = &self.receipt;
        writeln!(f, "mode: {}", self.mode.name())?;
        writeln!(f, "threads: {}", self.threads)?;
        match self.max_states {
            Some(max) => writeln!(f, "max states: {max}")?,
            None => writeln!(f, "max states: none")?,
        }
        writeln!(f, "ended: {}", self.ended)?;
        writeln!(f, "states: {}", r.states())?;
        writeln!(f, "events: {}", r.events())?;
        writeln!(f, "steps: {}", r.steps())?;
        writeln!(f, "depth: {}", r.depth())?;
        writeln!(f, "seconds: {:.3}", r.elapsed().as_secs_f64())?;
        if self.violated.is_empty() {
            writeln!(f, "violated: none")?;
        } else {
            writeln!(f, "violated: {}", self.violated.join(", "))?;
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
        for failure in &self.failures {
            writeln!(f, "failure: {}", failure.replace('\n', "\n  "))?;
        }
        let verdict = if self.passes() { "pass" } else { "fail" };
        write!(f, "verdict: {verdict}")
    }
}
