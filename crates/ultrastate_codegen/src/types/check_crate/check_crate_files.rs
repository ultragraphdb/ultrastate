// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;
use std::path::Path;

use super::CheckCrate;
use crate::GeneratedFile;
use crate::utils::wrap::inner_doc;

/// The files of a check crate that do not depend on the specification but through the names
/// they substitute, by path below `src/`. The texts are in `templates/check/`.
const TEMPLATES: [(&str, &str); 39] = [
    (
        "main.rs",
        include_str!("../../../templates/check/main.rs.in"),
    ),
    (
        "traits/mod.rs",
        include_str!("../../../templates/check/traits_mod.rs.in"),
    ),
    (
        "traits/alpha.rs",
        include_str!("../../../templates/check/traits_alpha.rs.in"),
    ),
    (
        "traits/alpha_state.rs",
        include_str!("../../../templates/check/traits_alpha_state.rs.in"),
    ),
    (
        "traits/decode.rs",
        include_str!("../../../templates/check/traits_decode.rs.in"),
    ),
    (
        "errors/mod.rs",
        include_str!("../../../templates/check/errors_mod.rs.in"),
    ),
    (
        "errors/check_error/mod.rs",
        include_str!("../../../templates/check/check_error.rs.in"),
    ),
    (
        "errors/check_error/check_error_display.rs",
        include_str!("../../../templates/check/check_error_display.rs.in"),
    ),
    (
        "errors/decode_error/mod.rs",
        include_str!("../../../templates/check/decode_error.rs.in"),
    ),
    (
        "errors/decode_error/decode_error_display.rs",
        include_str!("../../../templates/check/decode_error_display.rs.in"),
    ),
    (
        "types/alpha_check/mod.rs",
        include_str!("../../../templates/check/alpha_check.rs.in"),
    ),
    (
        "types/alpha_count/mod.rs",
        include_str!("../../../templates/check/alpha_count.rs.in"),
    ),
    (
        "types/alpha_count/alpha_count_display.rs",
        include_str!("../../../templates/check/alpha_count_display.rs.in"),
    ),
    (
        "types/check_args/mod.rs",
        include_str!("../../../templates/check/check_args.rs.in"),
    ),
    (
        "types/check_mode/mod.rs",
        include_str!("../../../templates/check/check_mode.rs.in"),
    ),
    (
        "types/check_report/mod.rs",
        include_str!("../../../templates/check/check_report.rs.in"),
    ),
    (
        "types/check_report/check_report_display.rs",
        include_str!("../../../templates/check/check_report_display.rs.in"),
    ),
    (
        "types/conformance_receipt/mod.rs",
        include_str!("../../../templates/check/conformance_receipt.rs.in"),
    ),
    (
        "types/conformance_receipt/conformance_receipt_claims.rs",
        include_str!("../../../templates/check/conformance_receipt_claims.rs.in"),
    ),
    (
        "types/conformance_receipt/conformance_receipt_display.rs",
        include_str!("../../../templates/check/conformance_receipt_display.rs.in"),
    ),
    (
        "types/conformance_receipt/conformance_receipt_gaps.rs",
        include_str!("../../../templates/check/conformance_receipt_gaps.rs.in"),
    ),
    (
        "types/conformance_receipt/conformance_receipt_run.rs",
        include_str!("../../../templates/check/conformance_receipt_run.rs.in"),
    ),
    (
        "types/control_run/mod.rs",
        include_str!("../../../templates/check/control_run.rs.in"),
    ),
    (
        "types/edge_counts/mod.rs",
        include_str!("../../../templates/check/edge_counts.rs.in"),
    ),
    (
        "types/obligation_steps/mod.rs",
        include_str!("../../../templates/check/obligation_steps.rs.in"),
    ),
    (
        "types/obligation_steps/obligation_steps_classes.rs",
        include_str!("../../../templates/check/obligation_steps_classes.rs.in"),
    ),
    (
        "types/obligation_steps/pair_worker.rs",
        include_str!("../../../templates/check/obligation_steps_worker.rs.in"),
    ),
    (
        "types/step_reads/mod.rs",
        include_str!("../../../templates/check/step_reads.rs.in"),
    ),
    (
        "types/step_agreement/mod.rs",
        include_str!("../../../templates/check/step_agreement.rs.in"),
    ),
    (
        "types/step_agreement/pairs.rs",
        include_str!("../../../templates/check/step_agreement_pairs.rs.in"),
    ),
    (
        "types/step_agreement/step_agreement_observer.rs",
        include_str!("../../../templates/check/step_agreement_observer.rs.in"),
    ),
    (
        "types/successor_sets/mod.rs",
        include_str!("../../../templates/check/successor_sets.rs.in"),
    ),
    (
        "types/successor_sets/edges.rs",
        include_str!("../../../templates/check/successor_sets_edges.rs.in"),
    ),
    (
        "types/successor_sets/successor_sets_observer.rs",
        include_str!("../../../templates/check/successor_sets_observer.rs.in"),
    ),
    (
        "types/successor_sets/successor_sets_search.rs",
        include_str!("../../../templates/check/successor_sets_search.rs.in"),
    ),
    (
        "utils/mod.rs",
        include_str!("../../../templates/check/utils_mod.rs.in"),
    ),
    (
        "utils/run.rs",
        include_str!("../../../templates/check/run.rs.in"),
    ),
    (
        "utils/receipt.rs",
        include_str!("../../../templates/check/receipt.rs.in"),
    ),
    (
        "utils/sources.rs",
        include_str!("../../../templates/check/sources.rs.in"),
    ),
];

/// What the receipt says of the outbox's capacity beside a replaced `NodeOut`, where the
/// specification's text gives it and where another replaced definition does; each continues a
/// string literal.
const CAPACITY: [&str; 2] = [
    " The outbox's capacity comes \\
                 from the specification's `NodeOut`, and the obligations check every step's \\
                 outbox against it.",
    " The outbox's capacity comes \\
                 from another replaced definition, which the specification's `NodeOut` reads, \\
                 and the obligations check every step's outbox against it.",
];

/// The tests of a check crate, by path below `tests/`. The texts are in `templates/check/`.
const TEST_TEMPLATES: [(&str, &str); 3] = [
    (
        "mod.rs",
        include_str!("../../../templates/check/tests_mod.rs.in"),
    ),
    (
        "utils/mod.rs",
        include_str!("../../../templates/check/tests_utils_mod.rs.in"),
    ),
    (
        "utils/run_tests.rs",
        include_str!("../../../templates/check/run_tests.rs.in"),
    ),
];

/// The most evaluations of the obligations' check that the check crate's tests repeat by default.
const MOST_REPEATED: u64 = 10_000_000;

impl CheckCrate<'_> {
    /// The crate: its manifest and every file below `src/` and `tests/`. Each body lacks the
    /// provenance header.
    #[must_use]
    pub fn files(&self) -> Vec<GeneratedFile> {
        let mut files = vec![GeneratedFile::new("Cargo.toml", self.manifest())];
        let mut add = |path: &str, body: String| {
            files.push(GeneratedFile::new(Path::new("src").join(path), body));
        };
        add("lib.rs", self.lib_file());
        add("types/mod.rs", self.types_file());
        add(
            &format!("types/{}/mod.rs", self.model_module()),
            self.model_file(),
        );
        let generated = self
            .alpha_files()
            .into_iter()
            .chain(self.decode_files())
            .chain(self.values_files())
            .chain(self.source_files());
        for (path, body) in generated {
            add(&path, body);
        }
        for (path, text) in TEMPLATES {
            add(path, self.substitute(text));
        }
        for (path, text) in TEST_TEMPLATES {
            files.push(GeneratedFile::new(
                Path::new("tests").join(path),
                self.substitute(text),
            ));
        }
        self.rooted(files)
    }

    /// `files` with each import of the core written `use ::core_name::`, when the core's name is
    /// also a module of this crate, which an import without the `::` may name instead.
    fn rooted(&self, files: Vec<GeneratedFile>) -> Vec<GeneratedFile> {
        let modules: BTreeSet<&str> = (files.iter())
            .flat_map(|file| file.path().iter())
            .filter_map(|part| part.to_str())
            .map(|part| part.strip_suffix(".rs").unwrap_or(part))
            .collect();
        if !modules.contains(self.core.as_str()) {
            return files;
        }
        let (bare, rooted) = (
            format!("\nuse {}::", self.core),
            format!("\nuse ::{}::", self.core),
        );
        files
            .iter()
            .map(|file| GeneratedFile::new(file.path(), file.body().replace(&bare, &rooted)))
            .collect()
    }

    /// `text` with the names of this crate, its core and the cluster in place of `__CHECK__`,
    /// `__CORE__`, `__MODEL__`, `__CLUSTER__` and `__NODES__`, and the obligations' budget, as
    /// `200_000_000`, in place of `__BUDGET__`; `__CAPACITY__` and `__REPLACED__` give way to what
    /// the receipt says of the definitions the configuration replaces, `__LONG__` to the
    /// attribute that ignores a long test, and `__REF__` to how a function takes a `Node`.
    fn substitute(&self, text: &str) -> String {
        let [written, replaced] = CAPACITY;
        let capacity = if self.capacity_written {
            written
        } else {
            replaced
        };
        text.replace("__CAPACITY__", capacity)
            .replace("__REPLACED__", &self.replaced())
            .replace("__LONG__", &self.long())
            .replace("__CHECK__", &self.name())
            .replace("__CORE__", &self.core)
            .replace("__MODEL__", &self.model_name())
            .replace("__CLUSTER__", self.cluster.name())
            .replace("__NODES__", self.cluster.nodes())
            .replace("__BUDGET__", &grouped(self.budget))
            .replace("__REF__", self.node_ref())
    }

    /// The attribute that ignores the test on the obligations' pairs when their check ran more
    /// than `MOST_REPEATED` evaluations; empty otherwise.
    fn long(&self) -> String {
        if self.evaluations <= MOST_REPEATED {
            return String::new();
        }
        format!(
            "#[ignore = \"repeats {} evaluations: run the mode obligation_steps\"]\n",
            grouped(self.evaluations)
        )
    }

    /// The statements that add to the receipt's gaps each definition but the core's `NodeOut`
    /// the configuration replaces, and whether the core may read it.
    fn replaced(&self) -> String {
        (self.replacements.iter())
            .map(|replaced| {
                let gap = if replaced.in_core() {
                    format!(
                        "`{}` as the specification writes it: the configuration sets `{}`, which \
                         the generated core and `tla-rs` both follow.",
                        replaced.name(),
                        replaced.line()
                    )
                } else {
                    format!(
                        "The definition that `{}` replaces, as the specification writes it: \
                         `tla-rs` follows the configuration's replacement. Only claims that \
                         `tla-rs` alone checks may read the definition; the generated core does \
                         not.",
                        replaced.line()
                    )
                };
                format!("\n        gaps.push({gap:?}.to_owned());")
            })
            .collect()
    }

    /// The manifest, below its header.
    fn manifest(&self) -> String {
        format!(
            "[package]\nname = \"{name}\"\ndescription = \"The conformance checks of {core}, \
             generated from {source}.tla: alpha, the cluster as an ultrastate_sweep model, step \
             agreement and successor sets against tla-rs\"\nedition.workspace = true\n# tla-rs \
             needs 1.90.\nrust-version = \"1.90\"\nversion.workspace = true\nlicense = \
             \"Apache-2.0\"\npublish = false\nautotests = false\n\n[[test]]\nname = \
             \"{name}_tests\"\npath = \"tests/mod.rs\"\n\n[dependencies]\n{core} = {{ path = \
             \"../{core}\" }}\ndashmap = \"6.1\"\nsha2 = \"0.11\"\nultrastate_reads.workspace = true\n\
             ultrastate_sweep.workspace = true\n\
             ultrastate_tla.workspace = true\n\n[lints]\nworkspace = true\n",
            name = self.name(),
            core = self.core,
            source = self.cluster.source_module(),
        )
    }

    /// `src/lib.rs`: the crate's documentation, its modules and its exports.
    fn lib_file(&self) -> String {
        let doc = inner_doc(&format!(
            "The conformance checks of `{core}`, generated from `{source}.tla`: α of each type \
             of the core to its `tla-rs` value and its inverse, the cluster as an \
             `ultrastate_sweep` model, α checked against `InitNode` and over every value of each \
             small type, step agreement with `Step` on the pairs the exploration applies and on \
             those the obligations admit, and equal successor sets against `Next`, through \
             `ultrastate_tla`'s oracle, the receipt that runs them all, and the binary `{name}` \
             that runs them. The core stays free of `tla-rs` and of `std`.",
            core = self.core,
            source = self.cluster.source_module(),
            name = self.name(),
        ));
        format!(
            "{doc}\nmod alpha;\nmod decode;\nmod errors;\nmod traits;\nmod types;\nmod utils;\n\
             mod values;\n\npub use errors::{{CheckError, DecodeError}};\npub use \
             traits::{{Alpha, AlphaState, Decode}};\npub use types::{{AlphaCheck, AlphaCount, \
             CheckArgs, CheckMode, CheckReport, ConformanceReceipt, ControlRun, EdgeCounts, \
             ObligationSteps, StepAgreement, StepReads, SuccessorSets, {model}}};\npub use \
             utils::receipt::{{verify_receipt, write_receipt}};\npub use utils::run::run;\n",
            model = self.model_name()
        )
    }

    /// `src/types/mod.rs`: a module per type.
    fn types_file(&self) -> String {
        let mut modules = vec![
            ("alpha_check", "AlphaCheck".to_owned()),
            ("alpha_count", "AlphaCount".to_owned()),
            ("check_args", "CheckArgs".to_owned()),
            ("check_mode", "CheckMode".to_owned()),
            ("check_report", "CheckReport".to_owned()),
            ("conformance_receipt", "ConformanceReceipt".to_owned()),
            ("control_run", "ControlRun".to_owned()),
            ("edge_counts", "EdgeCounts".to_owned()),
            ("obligation_steps", "ObligationSteps".to_owned()),
            ("step_agreement", "StepAgreement".to_owned()),
            ("step_reads", "StepReads".to_owned()),
            ("successor_sets", "SuccessorSets".to_owned()),
        ];
        let model_module = self.model_module();
        modules.push((&model_module, self.model_name()));
        modules.sort();
        let mods: String = modules.iter().map(|(m, _)| format!("mod {m};\n")).collect();
        let uses: String = modules
            .iter()
            .map(|(m, t)| format!("pub use {m}::{t};\n"))
            .collect();
        format!("//! The types of the checks, one module each.\n\n{mods}\n{uses}")
    }
}

/// `n` with its digits in groups of three, as a Rust literal: `200_000_000`.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('_');
        }
        out.push(digit);
    }
    out
}
