// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Verifies `@Proof.Spec.Assumptions (<instance>)` as a Rocq `Prop` goal.

use std::collections::{BTreeSet, VecDeque};

use super::ast_items::{PrintedDef, PrintedSpec};
use super::process::WorkDir;
use super::tool::RocqTool;
use crate::{CoreList, RustGenError};

const PROOF_PREFIX: &str = "Proof.Spec.";

/// Proves `@Proof.Spec.Assumptions (<instance>)` using pinned `rocq`.
pub(super) fn check_assumptions(
    work: &WorkDir,
    tool: &RocqTool,
    core_list: &CoreList,
    spec: &PrintedSpec,
) -> Result<(), RustGenError> {
    if spec.get("Assumptions").is_none() {
        return Err(RustGenError::at(
            "Assumptions",
            "the specification defines no `Assumptions`",
        ));
    }
    let unfolds = collect_unfolds(spec);
    let unfold_clause = if unfolds.is_empty() {
        String::new()
    } else {
        format!("unfold {}; ", unfolds.join(", "))
    };
    let inst = core_list.instance_gallina();
    let script = format!(
        "From Stdlib Require Import ZArith Lia Bool.\n\
         From UltraState Require Import Majority.\n\
         Require Proof.Spec.\n\
         Open Scope Z_scope.\n\
         Lemma assumptions_hold : @Proof.Spec.Assumptions ({inst}).\n\
         Proof.\n\
           {unfold_clause}unfold Member; cbn;\n\
           repeat match goal with |- _ /\\ _ => split end;\n\
           try reflexivity; try discriminate; try lia; try tauto; try congruence.\n\
         Qed.\n"
    );
    let probe = work.proof_dir().join("CheckAssumptions.v");
    std::fs::write(&probe, script)
        .map_err(|error| RustGenError::at(probe.display().to_string(), error.to_string()))?;
    tool.compile(work.lib_dir(), work.proof_dir(), &probe)
        .map(|_| ())
        .map_err(|error| {
            RustGenError::at(
                "Assumptions",
                format!(
                    "`Assumptions` does not hold at `{}`: {}",
                    core_list.instance_gallina(),
                    error.reason()
                ),
            )
        })
}

/// Collects `Assumptions` and every `Proof.Spec.*` definition it transitively references, in BFS
/// order so callers are unfolded before callees.
fn collect_unfolds(spec: &PrintedSpec) -> Vec<String> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    let mut unfolds = Vec::new();
    let _inserted = visited.insert("Assumptions".to_owned());
    queue.push_back("Assumptions".to_owned());
    while let Some(name) = queue.pop_front() {
        let Some(PrintedDef::Definition { body, .. }) = spec.get(&name) else {
            continue;
        };
        unfolds.push(format!("{PROOF_PREFIX}{name}"));
        let mut idents = Vec::new();
        body.collect_idents(&mut idents);
        for ident in idents {
            if let Some(target) = ident.strip_prefix(PROOF_PREFIX) {
                if visited.insert(target.to_owned()) {
                    queue.push_back(target.to_owned());
                }
            }
        }
    }
    unfolds
}
