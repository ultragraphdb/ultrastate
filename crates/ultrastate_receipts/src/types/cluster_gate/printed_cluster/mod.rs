// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Printing and parsing `Proof.Spec.{State, Init}` and `Proof.Exec.{StateX, StateXOK}` from
//! pinned `rocq`, with zero dependency on `ultrastate_rust`.

mod parse;

use std::collections::BTreeSet;

use crate::types::core_gate::printed_core::split_top_arrows;
use parse::{
    collect_exec_defs, extract_decl, extract_init_conjuncts, extract_module_exec,
    parse_history_indices, parse_member_pred, parse_record_fields,
};

/// One history field extracted from `Proof.Spec.State` and its index domains in `Init`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrintedHistory {
    name: String,
    is_set: bool,
    /// `(binder_name, domain_prop_using_binder_name)` pairs in declaration order.
    indices: Vec<(String, String)>,
}

impl PrintedHistory {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) const fn is_set(&self) -> bool {
        self.is_set
    }

    pub(crate) fn indices(&self) -> &[(String, String)] {
        &self.indices
    }
}

/// Declarations extracted from Rocq's printed output for a cluster specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrintedClusterInfo {
    nodes_field: String,
    net_field: String,
    net_x_field: String,
    member_pred: String,
    histories: Vec<PrintedHistory>,
    has_state_x_ok: bool,
    exec_defs: BTreeSet<String>,
}

impl PrintedClusterInfo {
    pub(crate) fn nodes_field(&self) -> &str {
        &self.nodes_field
    }

    pub(crate) fn net_field(&self) -> &str {
        &self.net_field
    }

    pub(crate) fn net_x_field(&self) -> &str {
        &self.net_x_field
    }

    /// Member proposition over binder `q` (extracted from conjunct 1 of `Init`).
    pub(crate) fn member_pred(&self) -> &str {
        &self.member_pred
    }

    pub(crate) fn histories(&self) -> &[PrintedHistory] {
        &self.histories
    }

    pub(crate) const fn has_state_x_ok(&self) -> bool {
        self.has_state_x_ok
    }

    pub(crate) fn has_exec_prop(&self, prop: &str) -> bool {
        self.exec_defs.contains(&format!("{prop}X"))
    }

    pub(crate) fn has_exec_explored(&self, prop: &str) -> bool {
        self.exec_defs.contains(&format!("{prop}_explored"))
    }

    pub(crate) fn has_still_x(&self) -> bool {
        self.exec_defs.contains("stillX")
    }

    /// Parses the output of [`cluster_print_probe`].
    pub(crate) fn parse(output: &str) -> Result<Self, String> {
        let state_decl = extract_decl(output, "Record State ")?;
        let state_fields = parse_record_fields(&state_decl)?;
        if state_fields.len() < 2 {
            return Err("Proof.Spec.State must have at least `nodes` and `net`".to_owned());
        }
        let (nodes_field, nodes_ty) = &state_fields[0];
        let (net_field, net_ty) = &state_fields[1];
        if split_top_arrows(nodes_ty).len() != 2 {
            return Err(format!(
                "Proof.Spec.State field `{nodes_field}` is not `Z -> Node`"
            ));
        }
        if !net_ty.ends_with(" -> Prop") || split_top_arrows(net_ty).len() != 2 {
            return Err(format!(
                "Proof.Spec.State field `{net_field}` is not `Message -> Prop`"
            ));
        }

        let init_conjuncts = extract_init_conjuncts(output)?;
        if init_conjuncts.len() < 2 {
            return Err("Proof.Spec.Init has fewer than 2 conjuncts".to_owned());
        }
        let member_pred = parse_member_pred(&init_conjuncts[0], nodes_field)?;
        let mut histories = Vec::with_capacity(state_fields.len() - 2);
        for (h_name, h_ty) in &state_fields[2..] {
            let parts = split_top_arrows(h_ty);
            let is_set = parts.last().is_some_and(|p| p == "Prop");
            let arity = if is_set {
                parts.len().saturating_sub(2)
            } else {
                parts.len().saturating_sub(1)
            };
            let conjunct = init_conjuncts
                .iter()
                .skip(2)
                .find(|c| c.contains(&format!("Proof.Spec.{h_name} ")))
                .ok_or_else(|| {
                    format!("Proof.Spec.Init is missing conjunct for history `{h_name}`")
                })?;
            let indices = parse_history_indices(conjunct, arity, h_name)?;
            histories.push(PrintedHistory {
                name: h_name.clone(),
                is_set,
                indices,
            });
        }

        let state_x_decl = extract_decl(output, "Record StateX ")?;
        let state_x_fields = parse_record_fields(&state_x_decl)?;
        if state_x_fields.len() < 2 {
            return Err("Proof.Exec.StateX must have at least `nodesX` and `netX`".to_owned());
        }
        let net_x_field = state_x_fields[1].0.clone();

        let exec_block = extract_module_exec(output)?;
        let exec_defs = collect_exec_defs(&exec_block);
        let has_state_x_ok =
            output.contains("Proof.Exec.StateXOK =") || exec_defs.contains("StateXOK");

        Ok(Self {
            nodes_field: nodes_field.clone(),
            net_field: net_field.clone(),
            net_x_field,
            member_pred,
            histories,
            has_state_x_ok,
            exec_defs,
        })
    }
}

/// Generates the probe printing `State`, `Init`, `StateX`, `StateXOK`, and `Module Proof.Exec`.
///
/// Omits `Import` so abbreviations expand to `UltraState.Majority.Member Proof.Spec.N q`.
pub(crate) const fn cluster_print_probe() -> &'static str {
    "From Proof Require Spec Exec.\n\
     Set Printing Fully Qualified.\n\
     Set Printing Width 100000.\n\
     Set Printing Depth 100000.\n\
     Print Proof.Spec.State.\n\
     Print Proof.Spec.Init.\n\
     Print Proof.Exec.StateX.\n\
     Print Proof.Exec.StateXOK.\n\
     Print Module Proof.Exec.\n"
}
