// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The manifest of a check crate and the roots of its library and its types.

use super::CheckCrate;
use crate::utils::names::snake;
use crate::utils::wrap::inner_doc;

impl CheckCrate<'_> {
    /// The manifest, below its header. A check crate is never published.
    pub(super) fn manifest(&self) -> String {
        let manifest = self.generated.manifest_kind();
        format!(
            "[package]\nname = \"{name}\"\ndescription = \"The conformance checks of {core}, \
             generated from {source}.tla: alpha, the {kind} as an ultrastate_sweep model, step \
             agreement and successor sets against tla-rs\"\n{package}autotests = false\n\n[[test]]\nname = \
             \"{name}_tests\"\npath = \"tests/mod.rs\"\n\n[dependencies]\n{core} = {{ path = \
             \"../{core}\" }}\ndashmap = \"6.1\"\nsha2 = \"0.11\"\n{reads}{sweep}{tla}{lints}",
            package = manifest.clone().unpublished().package(),
            reads = manifest.dependency("ultrastate_reads"),
            sweep = manifest.dependency("ultrastate_sweep"),
            tla = manifest.dependency("ultrastate_tla"),
            lints = manifest.lints(),
            name = self.name(),
            core = self.core,
            source = self.cluster.source_module(),
            kind = self.kind(),
        )
    }

    /// `src/lib.rs`: the crate's documentation, its modules and its exports.
    pub(super) fn lib_file(&self) -> String {
        let doc = inner_doc(&format!(
            "The conformance checks of `{core}`, generated from `{source}.tla`: α of each type \
             of the core to its `tla-rs` value and its inverse, the {kind} as an \
             `ultrastate_sweep` model, α checked against `InitNode` and over every value of each \
             small type, step agreement with `Step` on the pairs the exploration applies and on \
             those the obligations admit, and equal successor sets against `Next`, through \
             `ultrastate_tla`'s oracle, the receipt that runs them all, and the binary `{name}` \
             that runs them. The core stays free of `tla-rs` and of `std`.",
            core = self.core,
            source = self.cluster.source_module(),
            kind = self.kind(),
            name = self.name(),
        ));
        format!(
            "{doc}\nmod alpha;\nmod decode;\nmod errors;\nmod traits;\nmod types;\nmod utils;\n\
             mod values;\n\npub use errors::{{CheckError, DecodeError}};\npub use \
             traits::{{Alpha, AlphaState, Decode}};\npub use types::{{AlphaCheck, AlphaCount, \
             CheckArgs, CheckMode, CheckReport, ConformanceReceipt, ControlRun, EdgeCounts, \
             ObligationSteps, ReceiptSources, StepAgreement, StepReads, SuccessorSets, \
             {model}{states}}};\npub use \
             utils::receipt::{{verify_receipt, write_receipt}};\npub use utils::run::run;\n",
            model = self.model_name(),
            states = if self.is_machine() {
                format!(", Action, {}", self.cluster.name())
            } else {
                String::new()
            },
        )
    }

    /// `src/types/mod.rs`: a module per type.
    pub(super) fn types_file(&self) -> String {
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
            ("receipt_sources", "ReceiptSources".to_owned()),
            ("step_agreement", "StepAgreement".to_owned()),
            ("step_reads", "StepReads".to_owned()),
            ("successor_sets", "SuccessorSets".to_owned()),
        ];
        let model_module = self.model_module();
        modules.push((&model_module, self.model_name()));
        let state_module = snake(self.cluster.name());
        if self.is_machine() {
            modules.push(("action", "Action".to_owned()));
            modules.push((&state_module, self.cluster.name().to_owned()));
        }
        modules.sort();
        let mods: String = modules.iter().map(|(m, _)| format!("mod {m};\n")).collect();
        let uses: String = modules
            .iter()
            .map(|(m, t)| format!("pub use {m}::{t};\n"))
            .collect();
        format!("//! The types of the checks, one module each.\n\n{mods}\n{uses}")
    }
}
