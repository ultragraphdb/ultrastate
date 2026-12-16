// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 86a0d01b40f531351602879939389de9278cfe1df4f9d996fea0681201b0a830

//! The type `ControlRun`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The runs of the control, in order: each mode, held to the receipt's model, then to the
/// control's own.
const RUNS: [(&str, bool); 4] = [
    ("steps", true),
    ("edges", true),
    ("steps", false),
    ("edges", false),
];

/// The bug control, as a receipt runs it: the check binary of a core generated from a model
/// with a deliberate bug, run in the modes `steps` and `edges` on one thread, bounded at
/// [`ControlRun::BOUND`] states, held to the receipt's model and to the model the control was
/// generated from. The control is caught when both checks fail held to the receipt's model,
/// each naming a failure, and both pass held to its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRun {
    binary: PathBuf,
    outputs: Vec<(Option<i32>, String, String)>,
}

impl ControlRun {
    /// The states each run of the control explores at most.
    pub const BOUND: usize = 20_000;

    /// Runs the control `binary`, held to the model configuration `config` and to its own.
    #[must_use]
    pub fn run(binary: &Path, config: &Path) -> Self {
        let bound = format!("--max_states={}", Self::BOUND);
        let held = format!("--config={}", config.display());
        let outputs = RUNS
            .iter()
            .map(|&(mode, to_receipt)| {
                let mut command = Command::new(binary);
                let _: &mut Command = command.args([mode, "--threads=1", &bound]);
                if to_receipt {
                    let _: &mut Command = command.arg(&held);
                }
                match command.output() {
                    Ok(out) => (
                        out.status.code(),
                        String::from_utf8_lossy(&out.stdout).into_owned(),
                        String::from_utf8_lossy(&out.stderr).into_owned(),
                    ),
                    Err(error) => (None, String::new(), error.to_string()),
                }
            })
            .collect();
        Self {
            binary: binary.to_path_buf(),
            outputs,
        }
    }

    /// The control's file name.
    #[must_use]
    pub fn name(&self) -> String {
        self.binary.file_name().map_or_else(
            || self.binary.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// Why the control is not caught: one sentence per run that did not end as required.
    #[must_use]
    pub fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        for (&(mode, to_receipt), (code, printed, error)) in RUNS.iter().zip(&self.outputs) {
            let (held, want) = if to_receipt {
                ("this model", "fail naming a failure")
            } else {
                ("its own model", "pass")
            };
            let caught = if to_receipt {
                *code == Some(1) && line(printed, "failure").is_some()
            } else {
                *code == Some(0)
            };
            if !caught {
                let said = error.lines().next().or_else(|| line(printed, "verdict"));
                failures.push(format!(
                    "the control {} in mode {mode}, held to {held}, must {want}: exit {}, {}",
                    self.name(),
                    code.map_or_else(|| "none".to_owned(), |c| c.to_string()),
                    said.unwrap_or("no verdict")
                ));
            }
        }
        failures
    }

    /// The first line of the first failure of the check `mode`, held to the receipt's model.
    #[must_use]
    pub fn failure(&self, mode: &str) -> Option<&str> {
        self.printed(mode, true).and_then(|p| line(p, "failure"))
    }

    /// The constants of the control's own model, as its run in mode `steps` reports them.
    #[must_use]
    pub fn own_model(&self) -> Option<&str> {
        self.printed("steps", false).and_then(|p| line(p, "model"))
    }

    /// How the run of `mode` held to the control's own model ended.
    #[must_use]
    pub fn own_ended(&self, mode: &str) -> Option<&str> {
        self.printed(mode, false).and_then(|p| line(p, "ended"))
    }

    /// What the run of `mode`, held to the receipt's model when `to_receipt`, printed.
    fn printed(&self, mode: &str, to_receipt: bool) -> Option<&str> {
        RUNS.iter()
            .zip(&self.outputs)
            .find(|((m, held), _)| *m == mode && *held == to_receipt)
            .map(|(_, (_, printed, _))| printed.as_str())
    }
}

/// The value of the first report line `key: value` in `printed`.
fn line<'p>(printed: &'p str, key: &str) -> Option<&'p str> {
    printed
        .lines()
        .find_map(|l| l.strip_prefix(key).and_then(|rest| rest.strip_prefix(": ")))
}
