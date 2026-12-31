// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Top-level printed declarations (`Record`, `Inductive`, `Definition`, `PrintedSpec`).

use std::collections::BTreeMap;

use super::ast::{AstTerm, Binder};

/// A field of a printed `Record` or `Class`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedField {
    name: String,
    ty: AstTerm,
}

impl PrintedField {
    /// Creates a record field.
    #[must_use]
    pub const fn new(name: String, ty: AstTerm) -> Self {
        Self { name, ty }
    }

    /// Field name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Field type term.
    #[must_use]
    pub const fn ty(&self) -> &AstTerm {
        &self.ty
    }
}

/// A printed `Record` (or `Class`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedRecord {
    name: String,
    params: Vec<Binder>,
    sort: String,
    constructor: String,
    fields: Vec<PrintedField>,
}

impl PrintedRecord {
    /// Creates a printed record definition.
    #[must_use]
    pub const fn new(
        name: String,
        params: Vec<Binder>,
        sort: String,
        constructor: String,
        fields: Vec<PrintedField>,
    ) -> Self {
        Self {
            name,
            params,
            sort,
            constructor,
            fields,
        }
    }

    /// Short record name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Type parameters declared on the record header.
    #[must_use]
    pub fn params(&self) -> &[Binder] {
        &self.params
    }

    /// Record sort (`Set`, `Type`, `Prop`).
    #[must_use]
    pub fn sort(&self) -> &str {
        &self.sort
    }

    /// Record constructor name.
    #[must_use]
    pub fn constructor(&self) -> &str {
        &self.constructor
    }

    /// Record fields in declaration order.
    #[must_use]
    pub fn fields(&self) -> &[PrintedField] {
        &self.fields
    }
}

/// One constructor of a printed `Inductive` or `CoInductive`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedVariant {
    name: String,
    params: Vec<Binder>,
}

impl PrintedVariant {
    /// Creates a constructor variant.
    #[must_use]
    pub const fn new(name: String, params: Vec<Binder>) -> Self {
        Self { name, params }
    }

    /// Constructor name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Constructor parameter types and names (from `Arguments` lines when available).
    #[must_use]
    pub fn params(&self) -> &[Binder] {
        &self.params
    }

    /// Replaces parameter names from a trailing `Arguments` directive.
    pub fn apply_arg_names(&mut self, names: &[String]) {
        for (binder, name) in self.params.iter_mut().zip(names) {
            if !name.is_empty() && name != "_" {
                binder.set_name(name.clone());
            }
        }
    }
}

/// A printed `Inductive` or `CoInductive`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedInductive {
    name: String,
    params: Vec<Binder>,
    sort: String,
    coinductive: bool,
    variants: Vec<PrintedVariant>,
}

impl PrintedInductive {
    /// Creates a printed inductive definition.
    #[must_use]
    pub const fn new(
        name: String,
        params: Vec<Binder>,
        sort: String,
        coinductive: bool,
        variants: Vec<PrintedVariant>,
    ) -> Self {
        Self {
            name,
            params,
            sort,
            coinductive,
            variants,
        }
    }

    /// Short inductive name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Type parameters declared on the inductive header.
    #[must_use]
    pub fn params(&self) -> &[Binder] {
        &self.params
    }

    /// Inductive sort (`Set`, `Type`, `Prop`).
    #[must_use]
    pub fn sort(&self) -> &str {
        &self.sort
    }

    /// Whether the declaration is `CoInductive`.
    #[must_use]
    pub const fn is_coinductive(&self) -> bool {
        self.coinductive
    }

    /// Constructors in declaration order.
    #[must_use]
    pub fn variants(&self) -> &[PrintedVariant] {
        &self.variants
    }
}

/// Any printed item from `Proof.Spec`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrintedDef {
    /// A `Record` or `Class`.
    Record(PrintedRecord),
    /// An `Inductive` or `CoInductive`.
    Inductive(PrintedInductive),
    /// A transparent `Definition`.
    Definition {
        /// Fully qualified name.
        name: String,
        /// Printed body expression.
        body: AstTerm,
        /// Printed declared type signature.
        ty: AstTerm,
    },
}

impl PrintedDef {
    /// Collects all identifiers referenced by this item.
    pub fn collect_idents(&self, out: &mut Vec<String>) {
        match self {
            Self::Record(record) => {
                for param in &record.params {
                    param.ty().collect_idents(out);
                }
                for field in &record.fields {
                    field.ty.collect_idents(out);
                }
            }
            Self::Inductive(inductive) => {
                for param in &inductive.params {
                    param.ty().collect_idents(out);
                }
                for variant in &inductive.variants {
                    for param in &variant.params {
                        param.ty().collect_idents(out);
                    }
                }
            }
            Self::Definition { body, ty, .. } => {
                body.collect_idents(out);
                ty.collect_idents(out);
            }
        }
    }
}

/// All `Proof.Spec.*` definitions transitively reachable from the core root set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedSpec {
    defs: BTreeMap<String, PrintedDef>,
}

impl PrintedSpec {
    /// Wraps a map of short names (`Node`, `Step`, ...) to printed definitions.
    #[must_use]
    pub const fn new(defs: BTreeMap<String, PrintedDef>) -> Self {
        Self { defs }
    }

    /// Returns the definition named `short` (without `Proof.Spec.` prefix).
    #[must_use]
    pub fn get(&self, short: &str) -> Option<&PrintedDef> {
        self.defs.get(short)
    }

    /// Iterates over all loaded `(short_name, definition)` pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &PrintedDef)> {
        self.defs.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Number of loaded definitions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Whether no definitions were loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }
}
