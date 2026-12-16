// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 02:36:13 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla (ultrastate 8ff7e12dc89a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 575aeec3c838a40d0d25d0b401ea4ca359bd58d95a6997bbcc5a4730c4880199

//! The receipt as Markdown: the model, the claims, the disagreements, what is not claimed, the
//! commits, and the run. Everything above the section "Run" depends only on what the checks
//! found and the files they read.

use std::fmt;
use std::path::Path;

use ultrastate_tla::TlaModel;

use super::ConformanceReceipt;
use crate::utils::receipt::RUN_SECTION;
use crate::utils::sources::{relative, thousands};

impl fmt::Display for ConformanceReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "# Receipt of `paxos_multi`\n")?;
        writeln!(
            f,
            "Written by `paxos_multi_check receipt` from the results of the checks it ran, all of which \
             passed; a run with a failing check writes no receipt. `paxos_multi_check receipt --verify` \
             runs the checks again and fails unless everything above the section \"Run\" is \
             unchanged.\n"
        )?;
        self.model(f)?;
        self.claims(f)?;
        self.disagreements(f)?;
        self.not_claimed(f)?;
        self.commits(f)?;
        self.run_section(f)
    }
}

impl ConformanceReceipt {
    /// The section "Model": the configuration, the bounds, what it checks, and the reference
    /// files with the SHA-256 of each.
    fn model(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let here = self.file.parent().unwrap_or(Path::new(""));
        let name = file_name(&self.config);
        let root = self.config.file_stem().map(|s| s.to_string_lossy());
        writeln!(f, "## Model\n")?;
        writeln!(
            f,
            "- Configuration: [`{name}`]({}), root module `{}`",
            relative(here, &self.config),
            root.unwrap_or_default()
        )?;
        let bounds = if self.constants.is_empty() {
            "none".to_owned()
        } else {
            self.constants.join(", ")
        };
        writeln!(f, "- Bounds: {bounds}")?;
        let check = &self.model_check;
        writeln!(f, "- Invariants: {}", names(check.invariants()))?;
        writeln!(f, "- Properties: {}", names(check.properties()))?;
        let mut references: Vec<String> = (self.references.iter())
            .map(|(path, digest)| {
                let file = file_name(path);
                format!("[`paper/{file}`]({}) (`{digest}`)", relative(here, path))
            })
            .collect();
        if references.is_empty() {
            references.push("none beside the specification".to_owned());
        }
        writeln!(f, "- Reference: {}\n", references.join(", "))
    }

    /// The section "Disagreements": none, with what each check compared.
    fn disagreements(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pairs = self.steps.pairs().map_or(0, |(_, checked)| checked);
        let admitted = self
            .obligation_steps
            .obligations()
            .map_or(0, |s| s.checked());
        let states = self.edges.edges().map_or(0, |e| e.states());
        writeln!(f, "## Disagreements\n")?;
        writeln!(
            f,
            "None. `tla-rs` found no invariant or property violated, α no failure, and the \
             obligations none; `step` and `Step` agree on all {} reachable pairs and all {} \
             pairs the obligations admit; the initial states agree, and so do the successors of \
             all {} reachable states.\n",
            thousands(pairs),
            thousands(admitted),
            thousands(states)
        )
    }

    /// The section "Commits": the values of the generated files' headers, their code by content,
    /// the `tla-rs` the checks ran on, and the specification by content.
    fn commits(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## Commits\n")?;
        writeln!(
            f,
            "The headers of the files of `paxos_multi` and `paxos_multi_check` record the generator, the \
             parser, the source and its commit, and the obligations, each value with the files \
             that carry it:\n"
        )?;
        for (key, values) in &self.headers {
            for (value, files) in values {
                writeln!(f, "- {key}: `{value}`: {files} files")?;
            }
        }
        let (files, content) = &self.content;
        writeln!(
            f,
            "\nThe code below the headers, by the SHA-256 of the `Content:` lines of the {files} \
             files in path order: `{content}`."
        )?;
        writeln!(
            f,
            "\nThe checks ran on `tla-rs` {}, `ultrastate_tla`'s pin. The specification, by the \
             SHA-256 of the configuration and of each module the model reads:\n",
            TlaModel::TLA_RS_REV
        )?;
        for (name, digest) in &self.digests {
            writeln!(f, "- `{name}`: `{digest}`")?;
        }
        writeln!(f)
    }

    /// The section "Run": the repository's commit, the threads and each check's time, which
    /// change from run to run.
    fn run_section(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{RUN_SECTION}\n")?;
        writeln!(
            f,
            "Not compared by `--verify`: it changes from run to run.\n"
        )?;
        writeln!(f, "- Commit: `{}`", self.commit)?;
        writeln!(f, "- Threads: {}", self.threads)?;
        for (check, elapsed) in &self.times {
            writeln!(f, "- {check}: {:.1} s", elapsed.as_secs_f64())?;
        }
        let total: f64 = self.times.iter().map(|(_, e)| e.as_secs_f64()).sum();
        write!(f, "- Total: {total:.1} s")
    }
}

/// `names` as code spans, joined by commas and a final "and"; "none" for none.
pub(super) fn names<S: AsRef<str>>(names: &[S]) -> String {
    let spans: Vec<String> = names.iter().map(|n| format!("`{}`", n.as_ref())).collect();
    plain(&spans)
}

/// `items` joined by commas and a final "and"; "none" for none.
pub(super) fn plain(items: &[String]) -> String {
    match items.split_last() {
        None => "none".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The file name of `path`.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}
