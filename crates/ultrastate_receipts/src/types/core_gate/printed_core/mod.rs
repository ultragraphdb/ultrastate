// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Printing and parsing `Proof.Spec` declarations from pinned `rocq` without depending on
//! `ultrastate_rust`.

mod parse;

use std::collections::BTreeMap;

pub(crate) use parse::{parse_of_message, parse_spec_print, split_top_arrows};

/// Shape of one `Node` field as Rocq printed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CoreFieldKind {
    /// Non-function field (`Z`, `bool`, enum, record, list, etc.).
    Plain,
    /// One-argument function or set (`Z -> T`).
    Fun1,
    /// Two-argument boolean relation (`Z -> Z -> bool`).
    Set2D,
}

/// One field of `Proof.Spec.Node`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CoreField {
    name: String,
    kind: CoreFieldKind,
}

impl CoreField {
    pub(super) fn new(name: String, kind: CoreFieldKind) -> Self {
        Self { name, kind }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn kind(&self) -> &CoreFieldKind {
        &self.kind
    }
}

/// One constructor of `Proof.Spec.Event`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CoreVariant {
    name: String,
    param_types: Vec<String>,
}

impl CoreVariant {
    pub(super) fn new(name: String, param_types: Vec<String>) -> Self {
        Self { name, param_types }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn param_types(&self) -> &[String] {
        &self.param_types
    }
}

/// Declarations extracted from Rocq's printed output for `Proof.Spec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrintedCoreSpec {
    node_fields: Vec<CoreField>,
    event_variants: Vec<CoreVariant>,
    out_elem_type: String,
    is_cluster: bool,
    has_node_eq: bool,
    init_takes_param: bool,
    arrival_message: BTreeMap<String, String>,
    assumptions_unfolds: Vec<String>,
}

impl PrintedCoreSpec {
    pub(super) fn new(
        node_fields: Vec<CoreField>,
        event_variants: Vec<CoreVariant>,
        out_elem_type: String,
        is_cluster: bool,
        has_node_eq: bool,
        init_takes_param: bool,
        assumptions_unfolds: Vec<String>,
    ) -> Self {
        Self {
            node_fields,
            event_variants,
            out_elem_type,
            is_cluster,
            has_node_eq,
            init_takes_param,
            arrival_message: BTreeMap::new(),
            assumptions_unfolds,
        }
    }

    pub(crate) fn node_fields(&self) -> &[CoreField] {
        &self.node_fields
    }

    pub(crate) fn event_variants(&self) -> &[CoreVariant] {
        &self.event_variants
    }

    pub(crate) fn out_elem_type(&self) -> &str {
        &self.out_elem_type
    }

    pub(crate) const fn is_cluster(&self) -> bool {
        self.is_cluster
    }

    pub(crate) const fn has_node_eq(&self) -> bool {
        self.has_node_eq
    }

    pub(crate) const fn init_takes_param(&self) -> bool {
        self.init_takes_param
    }

    pub(crate) fn arrival_message(&self) -> &BTreeMap<String, String> {
        &self.arrival_message
    }

    pub(crate) fn set_arrival_message(&mut self, map: BTreeMap<String, String>) {
        self.arrival_message = map;
    }

    pub(crate) fn assumptions_unfolds(&self) -> &[String] {
        &self.assumptions_unfolds
    }
}

/// Generates the probe that prints `Node`, `Event`, `NodeOut`, `Assumptions`, `InitNode`, and
/// the `Proof.Spec` module signature at `instance`.
pub(crate) fn spec_print_probe(instance: &str) -> String {
    format!(
        "From Stdlib Require Import ZArith.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Set Printing Fully Qualified.\n\
         Set Printing Width 100000.\n\
         Set Printing Depth 100000.\n\
         Print Proof.Spec.Node.\n\
         Print Proof.Spec.Event.\n\
         Print Proof.Spec.NodeOut.\n\
         Print Proof.Spec.Assumptions.\n\
         Check Proof.Spec.InitNode.\n\
         Print Module Proof.Spec.\n"
    )
}

/// Generates the follow-up probe printing `Proof.Spec.of_message` for cluster specifications.
pub(crate) fn of_message_print_probe() -> String {
    "From Proof Require Spec.\n\
     Set Printing Fully Qualified.\n\
     Set Printing Width 100000.\n\
     Set Printing Depth 100000.\n\
     Print Proof.Spec.of_message.\n"
        .to_owned()
}
