// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Deterministic list-constructor table (`L<i>'`, `C<i>'`, `N<i>'`) shared between
//! `Text.v` and `src/bin/check/states_{emit,read}.rs`.

use std::collections::BTreeMap;

use super::histories::{HistoryElem, HistoryField};
use crate::{CoreDomains, FieldDomain};

/// Element shape of one `L<i>'` / `C<i>'` / `N<i>'` definition in `Text.v`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListElemShape {
    /// Simple single-argument cons (`C<i>' a r := cons a r`).
    Single(String),
    /// Pair-unpacking cons (`C<i>' a b r := cons (a, b) r`).
    Pair(String, String),
    /// Triple-unpacking cons (`C<i>' a b c r := cons ((a, b), c) r`).
    Triple(String, String, String),
}

/// One numbered list helper group (`L<id>'`, `C<id>'`, `N<id>'`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListTypeEntry {
    id: usize,
    shape: ListElemShape,
}

impl ListTypeEntry {
    /// 1-based identifier matching `L<id>'`, `C<id>'`, `N<id>'`.
    #[must_use]
    pub const fn id(&self) -> usize {
        self.id
    }

    /// Element cons shape.
    #[must_use]
    pub const fn shape(&self) -> &ListElemShape {
        &self.shape
    }

    /// Gallina element type (e.g. `Z`, `(Z * Z)`, `Node'`, `Message`).
    #[must_use]
    pub fn elem_gallina_type(&self) -> String {
        match &self.shape {
            ListElemShape::Single(t) => t.clone(),
            ListElemShape::Pair(a, b) => format!("({a} * {b})"),
            ListElemShape::Triple(a, b, c) => format!("(({a} * {b}) * {c})"),
        }
    }
}

/// Deterministic ordered registry of every list helper emitted into `Text.v`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListTypeTable {
    entries: Vec<ListTypeEntry>,
    index: BTreeMap<ListElemShape, usize>,
}

impl ListTypeTable {
    /// Builds the deterministic table for `Node'` (or `Node`), `Message`, and all histories.
    #[must_use]
    pub fn build(domains: &CoreDomains, node_ty_name: &str, histories: &[HistoryField]) -> Self {
        let mut table = Self::default();
        // Node backing lists (in field order).
        if let Some(fields) = domains.record_fields("Node") {
            for (_, dom) in fields {
                table.register_field_domain(dom);
            }
        }
        // Cluster `ns : list Node'` and `net / sent : list Message`.
        let _ns = table.intern(ListElemShape::Single(node_ty_name.to_owned()));
        let _ms = table.intern(ListElemShape::Single("Message".to_owned()));
        // History lists (element list first, then nested outer lists).
        for hist in histories {
            let mut ty = table.register_history_elem(hist.elem());
            for _ in hist.indices() {
                let id = table.intern(ListElemShape::Single(ty));
                ty = format!("L{id}'");
            }
        }
        table
    }

    /// All entries in deterministic 1-based order.
    #[must_use]
    pub fn entries(&self) -> &[ListTypeEntry] {
        &self.entries
    }

    /// Returns the 1-based ID for `shape`, if registered.
    #[must_use]
    pub fn get(&self, shape: &ListElemShape) -> Option<usize> {
        self.index.get(shape).copied()
    }

    /// Returns the 1-based ID for a single-argument list of `elem_ty`.
    #[must_use]
    pub fn single_id(&self, elem_ty: &str) -> Option<usize> {
        self.get(&ListElemShape::Single(elem_ty.to_owned()))
    }

    fn intern(&mut self, shape: ListElemShape) -> usize {
        if let Some(&id) = self.index.get(&shape) {
            return id;
        }
        let id = self.entries.len() + 1;
        self.entries.push(ListTypeEntry {
            id,
            shape: shape.clone(),
        });
        let _prev = self.index.insert(shape, id);
        id
    }

    fn register_field_domain(&mut self, dom: &FieldDomain) {
        match dom {
            FieldDomain::Fun { value, .. } => {
                let ty = match value.as_ref() {
                    FieldDomain::IntRange { .. } => "Z".to_owned(),
                    FieldDomain::Bool => "bool".to_owned(),
                    FieldDomain::Enum(n)
                    | FieldDomain::Record(n)
                    | FieldDomain::OptRecord { record: n, .. }
                    | FieldDomain::Inductive(n) => n.clone(),
                    FieldDomain::Set { .. } => "Bits".to_owned(),
                    FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
                        self.register_field_domain(elem);
                        format!("list {}", field_elem_ty(elem))
                    }
                    FieldDomain::Fun { .. } | FieldDomain::Set2D { .. } => "Z".to_owned(),
                };
                let _id = self.intern(ListElemShape::Single(ty));
            }
            FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
                self.register_field_domain(elem);
                let _id = self.intern(ListElemShape::Single(field_elem_ty(elem)));
            }
            FieldDomain::Set2D { .. } => {
                let _id = self.intern(ListElemShape::Single("Bits".to_owned()));
            }
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::OptRecord { .. }
            | FieldDomain::Inductive(_)
            | FieldDomain::Set { .. } => {}
        }
    }

    fn register_history_elem(&mut self, elem: &HistoryElem) -> String {
        let shape = match elem {
            HistoryElem::IntRange { .. } => ListElemShape::Single("Z".to_owned()),
            HistoryElem::Bool => ListElemShape::Single("bool".to_owned()),
            HistoryElem::Enum(n) | HistoryElem::Record(n) => ListElemShape::Single(n.clone()),
            HistoryElem::Pair(a, b) => ListElemShape::Pair(a.gallina_type(), b.gallina_type()),
            HistoryElem::Triple(a, b, c) => {
                ListElemShape::Triple(a.gallina_type(), b.gallina_type(), c.gallina_type())
            }
        };
        let id = self.intern(shape);
        format!("L{id}'")
    }
}

fn field_elem_ty(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "Z".to_owned(),
        FieldDomain::Bool => "bool".to_owned(),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => n.clone(),
        FieldDomain::Set { .. } => "Bits".to_owned(),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("list {}", field_elem_ty(elem))
        }
        FieldDomain::Fun { value, .. } => format!("Z -> {}", field_elem_ty(value)),
        FieldDomain::Set2D { .. } => "Z -> Bits".to_owned(),
    }
}
