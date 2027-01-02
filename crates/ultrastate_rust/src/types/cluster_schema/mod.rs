// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Shared analyzed cluster model consumed by `covering_emit`, `text_emit`, and `explore_emit`.

mod ast_eval;
mod extract;
mod histories;
mod histories_extract;
mod list_types;

use std::collections::BTreeSet;

use ast_eval::peel_fun;
use extract::{
    build_properties, extract_init_x_args, extract_member_info, extract_take_parts,
    extract_take_x_args, resolve_still_x, validate_set_directives,
};
pub use histories::{HistoryElem, HistoryField, HistoryIndex, HistoryKind, IndexPred};
use histories_extract::extract_histories;
pub use list_types::{ListElemShape, ListTypeEntry, ListTypeTable};

use crate::{
    AstTerm, CoreDomains, CoreList, CoreShape, FieldDomain, PrintedCluster, PrintedDef,
    PrintedSpec, RustGenError, SearchMode,
};

/// Analyzed metadata for one property declared in `proof.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterProperty {
    name: String,
    has_exec_x: bool,
    has_explored: bool,
    has_exists_over_set_history: bool,
    exec_x_body: Option<AstTerm>,
}

impl ClusterProperty {
    /// Property name from `proof.txt`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether `Proof.Exec.<Name>X` exists.
    #[must_use]
    pub const fn has_exec_x(&self) -> bool {
        self.has_exec_x
    }

    /// Whether `Proof.Exec.<Name>_explored` exists.
    #[must_use]
    pub const fn has_explored(&self) -> bool {
        self.has_explored
    }

    /// Whether unfolding the property introduces `exists` whose body touches a set-typed history.
    #[must_use]
    pub const fn has_exists_over_set_history(&self) -> bool {
        self.has_exists_over_set_history
    }

    /// Printed body of `Proof.Exec.<Name>X`, when decided.
    #[must_use]
    pub const fn exec_x_body(&self) -> Option<&AstTerm> {
        self.exec_x_body.as_ref()
    }
}

/// Complete analyzed schema of a cluster specification for covering, `Text.v`, and explorer emission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterSchema {
    member_pred: Option<String>,
    node_count: usize,
    nodes_field: String,
    nodes_x_field: String,
    net_field: String,
    net_x_field: String,
    histories: Vec<HistoryField>,
    properties: Vec<ClusterProperty>,
    still_x_body: Option<AstTerm>,
    node_has_bits: bool,
    list_types: ListTypeTable,
    take_node_var: String,
    take_proc_var: String,
    take_event_var: String,
    take_state_var: String,
    take_result_var: String,
}

impl ClusterSchema {
    /// Analyzes `spec`, `cluster`, `shape`, `domains`, and `core_list` into a validated schema.
    ///
    /// # Errors
    /// Returns [`RustGenError`] if covering directives fail validation, `still computed` lacks
    /// `stillX`/`stillX_ok`, or required `State`/`StateX`/`Take`/`takeX` patterns are missing.
    pub fn analyze(
        spec: &PrintedSpec,
        cluster: &PrintedCluster,
        _shape: &CoreShape,
        domains: &CoreDomains,
        core_list: &CoreList,
    ) -> Result<Self, RustGenError> {
        let (nodes_field, net_field, nodes_x_field, net_x_field, state_x_ok_body) =
            read_state_headers(cluster)?;
        let (_, state_x_ok_inner) = peel_fun(state_x_ok_body);
        let (member_pred, node_count) =
            extract_member_info(state_x_ok_inner, spec, cluster, domains)?;
        let (take_proc_var, take_event_var, take_state_var, take_result_var, take_conjuncts) =
            extract_take_parts(cluster)?;
        let take_x_args = extract_take_x_args(cluster)?;
        let init_x_args = extract_init_x_args(cluster)?;
        let histories = extract_histories(
            spec,
            cluster,
            domains,
            state_x_ok_inner,
            &take_conjuncts,
            &take_x_args,
            &init_x_args,
        )?;
        validate_set_directives(core_list, &histories)?;
        if core_list.cluster().search_mode() == Some(SearchMode::Covering) {
            core_list.cluster().validate_for_covering(
                true,
                !histories.is_empty(),
                cluster.explored_properties(),
            )?;
        }
        let still_x_body = resolve_still_x(cluster, core_list)?;
        let set_hist_names: BTreeSet<String> = histories
            .iter()
            .filter(|h| h.is_set())
            .map(|h| h.name().to_owned())
            .collect();
        let properties = build_properties(cluster, &set_hist_names);
        let node_has_bits = domains.record_fields("Node").is_some_and(|fs| {
            fs.iter()
                .any(|(_, d)| matches!(d, FieldDomain::Set { .. } | FieldDomain::Set2D { .. }))
        });
        let node_ty_name = if node_has_bits { "Node'" } else { "Node" };
        let list_types = ListTypeTable::build(domains, node_ty_name, &histories);
        let take_node_var = format!("({nodes_field} {take_state_var} {take_proc_var})");
        Ok(Self {
            member_pred,
            node_count,
            nodes_field,
            nodes_x_field,
            net_field,
            net_x_field,
            histories,
            properties,
            still_x_body,
            node_has_bits,
            list_types,
            take_node_var,
            take_proc_var,
            take_event_var,
            take_state_var,
            take_result_var,
        })
    }

    /// Named unary predicate for node identities (e.g. `Some("Priest")`), if present.
    #[must_use]
    pub fn member_pred(&self) -> Option<&str> {
        self.member_pred.as_deref()
    }

    /// Gallina membership predicate over `var`.
    #[must_use]
    pub fn member_gallina(&self, var: &str) -> String {
        match &self.member_pred {
            Some(p) => format!("{p} {var}"),
            None => format!("Member N {var}"),
        }
    }

    /// Number of nodes (`N`) at the core's instance.
    #[must_use]
    pub const fn node_count(&self) -> usize {
        self.node_count
    }

    /// Nodes map field name on `State` (`nodes`).
    #[must_use]
    pub fn nodes_field(&self) -> &str {
        &self.nodes_field
    }

    /// Nodes map field name on `StateX` (`nodesX`).
    #[must_use]
    pub fn nodes_x_field(&self) -> &str {
        &self.nodes_x_field
    }

    /// Network field name on `State` (`net`).
    #[must_use]
    pub fn net_field(&self) -> &str {
        &self.net_field
    }

    /// Network field name on `StateX` (`netX`).
    #[must_use]
    pub fn net_x_field(&self) -> &str {
        &self.net_x_field
    }

    /// History fields in `State` declaration order.
    #[must_use]
    pub fn histories(&self) -> &[HistoryField] {
        &self.histories
    }

    /// Properties from `proof.txt` in exact file order.
    #[must_use]
    pub fn properties(&self) -> &[ClusterProperty] {
        &self.properties
    }

    /// Printed body of `Proof.Exec.stillX` when `still computed`.
    #[must_use]
    pub const fn still_x_body(&self) -> Option<&AstTerm> {
        self.still_x_body.as_ref()
    }

    /// Whether `Node` contains `Set` or `Set2D` fields requiring `Node'` with `Bits`.
    #[must_use]
    pub const fn node_has_bits(&self) -> bool {
        self.node_has_bits
    }

    /// Deterministic `L<i>'`/`C<i>'`/`N<i>'` table.
    #[must_use]
    pub const fn list_types(&self) -> &ListTypeTable {
        &self.list_types
    }

    /// Bound node expression in `Take` (`(nodes st p)`).
    #[must_use]
    pub fn take_node_var(&self) -> &str {
        &self.take_node_var
    }

    /// Process binder name in `Take`.
    #[must_use]
    pub fn take_proc_var(&self) -> &str {
        &self.take_proc_var
    }

    /// Event binder name in `Take`.
    #[must_use]
    pub fn take_event_var(&self) -> &str {
        &self.take_event_var
    }

    /// State binder name in `Take`.
    #[must_use]
    pub fn take_state_var(&self) -> &str {
        &self.take_state_var
    }

    /// `let` binder name for `Step (nodes st p) e` in `Take`.
    #[must_use]
    pub fn take_result_var(&self) -> &str {
        &self.take_result_var
    }
}

fn read_state_headers(
    cluster: &PrintedCluster,
) -> Result<(String, String, String, String, &AstTerm), RustGenError> {
    let Some(PrintedDef::Record(state_rec)) = cluster.spec_defs().get("State") else {
        return Err(RustGenError::at("State", "missing `State` record"));
    };
    let Some(PrintedDef::Record(state_x_rec)) = cluster.exec_defs().get("StateX") else {
        return Err(RustGenError::at("StateX", "missing `StateX` record"));
    };
    if state_rec.fields().len() < 2 || state_x_rec.fields().len() < 2 {
        return Err(RustGenError::at(
            "State",
            "cluster `State` must declare at least `nodes` and `net`",
        ));
    }
    let Some(PrintedDef::Definition {
        body: state_x_ok_body,
        ..
    }) = cluster.exec_defs().get("StateXOK")
    else {
        return Err(RustGenError::at(
            "StateXOK",
            "missing `StateXOK` in `Exec.v`",
        ));
    };
    Ok((
        state_rec.fields()[0].name().to_owned(),
        state_rec.fields()[1].name().to_owned(),
        state_x_rec.fields()[0].name().to_owned(),
        state_x_rec.fields()[1].name().to_owned(),
        state_x_ok_body,
    ))
}
