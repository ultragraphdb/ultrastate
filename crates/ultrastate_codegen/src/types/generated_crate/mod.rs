// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod generated_crate_files;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ultrastate_tla::IntSet;

use crate::{
    CrateManifest, CrateSubject, FnItem, GeneratedCluster, IntRange, IntStorage, TypeDef, TypeItem,
};

/// The items of a generated crate, before they are laid out in files: constants, type aliases,
/// types, functions and helpers, each named, with the subject its documentation names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCrate {
    subject: CrateSubject,
    source_module: String,
    source_file: PathBuf,
    constants: Vec<(String, String)>,
    aliases: Vec<(String, String)>,
    types: Vec<TypeItem>,
    fns: Vec<FnItem>,
    helpers: Vec<(String, String)>,
    multiple: bool,
    integers: IntStorage,
    int_type: String,
    set_type: String,
    int_range: IntRange,
    set_values: Option<IntRange>,
    domains: BTreeMap<String, IntSet>,
    cluster: Option<GeneratedCluster>,
    defs: Vec<TypeDef>,
    small_node: bool,
    omitted: Vec<String>,
    manifest: CrateManifest,
}

/// The parts [`GeneratedCrate::new`] takes, by name.
pub(crate) struct CrateItems {
    /// The constants by name; the local events, `LOCAL_EVENT`, last.
    pub constants: Vec<(String, String)>,
    /// The aliases `Int` and `Set`.
    pub aliases: Vec<(String, String)>,
    /// The types.
    pub types: Vec<TypeItem>,
    /// The functions.
    pub fns: Vec<FnItem>,
    /// The helpers the code calls.
    pub helpers: Vec<(String, String)>,
    /// How the crate holds integers.
    pub integers: IntStorage,
    /// The storage types of `Int` and `Set`.
    pub storage: (String, String),
    /// The values `Int` holds, those a `Set` holds if any set was met, and the domain
    /// constants by name with their values.
    pub values: (IntRange, Option<IntRange>, BTreeMap<String, IntSet>),
    /// The cluster, when the root specification is one.
    pub cluster: Option<GeneratedCluster>,
    /// The definitions of the types, the cluster's included.
    pub defs: Vec<TypeDef>,
    /// Whether a `Node` may fit in eight bytes.
    pub small_node: bool,
    /// What the crate leaves out and why, a sentence each.
    pub omitted: Vec<String>,
}

impl CrateItems {
    /// Every text of the crate's code, the cluster's included.
    pub(crate) fn texts(&self) -> impl Iterator<Item = &str> {
        let cluster_types = self.cluster.iter().flat_map(GeneratedCluster::types);
        let types = (self.types.iter().chain(cluster_types)).flat_map(|t| {
            std::iter::once(t.def()).chain(t.impls().iter().map(|(_, c)| c.as_str()))
        });
        let cluster = self.cluster.iter().flat_map(|cluster| {
            std::iter::once(cluster.state())
                .chain(cluster.events().map(|(_, code)| code.as_str()))
                .chain(cluster.impls().iter().map(|(_, code)| code.as_str()))
        });
        let named = [&self.constants, &self.aliases, &self.helpers];
        let named = named.into_iter().flatten().map(|(_, code)| code.as_str());
        let fns = self.fns.iter().map(FnItem::code);
        named.chain(types).chain(fns).chain(cluster)
    }
}

impl GeneratedCrate {
    pub(crate) fn new(
        subject: CrateSubject,
        (source_module, source_file): (&str, &Path),
        items: CrateItems,
        multiple: bool,
    ) -> Self {
        Self {
            subject,
            source_module: source_module.to_owned(),
            source_file: source_file.to_path_buf(),
            constants: items.constants,
            aliases: items.aliases,
            types: items.types,
            fns: items.fns,
            helpers: items.helpers,
            multiple,
            integers: items.integers,
            int_type: items.storage.0,
            set_type: items.storage.1,
            int_range: items.values.0,
            set_values: items.values.1,
            domains: items.values.2,
            cluster: items.cluster,
            defs: items.defs,
            small_node: items.small_node,
            omitted: items.omitted,
            manifest: CrateManifest::default(),
        }
    }

    /// This crate, whose manifest, and that of its check crate, is `manifest`; one that inherits
    /// from UltraState's workspace otherwise.
    #[must_use]
    pub fn with_manifest(self, manifest: CrateManifest) -> Self {
        Self { manifest, ..self }
    }

    /// How the crate's manifest states what a workspace can give it.
    pub(crate) fn manifest_kind(&self) -> &CrateManifest {
        &self.manifest
    }

    /// The module of the specification the crate implements, which defines `Step`.
    #[must_use]
    pub fn source_module(&self) -> &str {
        &self.source_module
    }

    /// The file of the module that defines `Step`.
    #[must_use]
    pub fn source_file(&self) -> &Path {
        &self.source_file
    }

    /// What the documentation calls the node.
    #[must_use]
    pub fn subject(&self) -> &CrateSubject {
        &self.subject
    }

    /// Whether the crate also steps in place, through `step_in_place`.
    #[must_use]
    pub fn steps_in_place(&self) -> bool {
        self.fns.iter().any(|f| f.name() == "step_in_place")
    }

    /// Whether the crate is laid out one module per type and arm.
    #[must_use]
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// The type expressions compute in: `i32`, or `i64` where `Int` is unsigned.
    #[must_use]
    pub fn compute_type(&self) -> &'static str {
        self.integers.compute()
    }

    /// How the crate holds integers.
    #[must_use]
    pub fn integers(&self) -> IntStorage {
        self.integers
    }

    /// The storage type of `Int`: `i8`, `i16` or `i32`, or `u8`, `u16`, `u32` or `u64`.
    #[must_use]
    pub fn int_type(&self) -> &str {
        &self.int_type
    }

    /// The storage type of `Set`: `u8`, `u16`, `u32` or `u64`.
    #[must_use]
    pub fn set_type(&self) -> &str {
        &self.set_type
    }

    /// The values of the model's integer domains `Int` holds: the least and greatest of every
    /// domain met, and 0.
    #[must_use]
    pub fn int_range(&self) -> IntRange {
        self.int_range
    }

    /// The values a `Set` holds: bit `x` holds the value `x`. `None` when no set was met.
    #[must_use]
    pub fn set_values(&self) -> Option<IntRange> {
        self.set_values
    }

    /// The domain constants by name, each with its values. The crate holds one of
    /// more than 65,536 values without a gap as a range.
    #[must_use]
    pub fn domains(&self) -> &BTreeMap<String, IntSet> {
        &self.domains
    }

    /// Whether a `Node` may fit in eight bytes: a function then takes it by value, as
    /// `clippy::trivially_copy_pass_by_ref` asks.
    pub(crate) fn has_small_node(&self) -> bool {
        self.small_node
    }

    /// The constants by name, with their code.
    #[must_use]
    pub fn constants(&self) -> &[(String, String)] {
        &self.constants
    }

    /// The type aliases by name, with their code.
    #[must_use]
    pub fn aliases(&self) -> &[(String, String)] {
        &self.aliases
    }

    /// The types.
    #[must_use]
    pub fn types(&self) -> &[TypeItem] {
        &self.types
    }

    /// The functions, each after the functions it calls.
    #[must_use]
    pub fn functions(&self) -> &[FnItem] {
        &self.fns
    }

    /// The helpers the code calls, by name, with their code.
    #[must_use]
    pub fn helpers(&self) -> &[(String, String)] {
        &self.helpers
    }

    /// The cluster, when the root specification is one.
    #[must_use]
    pub fn cluster(&self) -> Option<&GeneratedCluster> {
        self.cluster.as_ref()
    }

    /// The definitions of the types, the cluster's included, each after the types it uses.
    #[must_use]
    pub fn type_defs(&self) -> &[TypeDef] {
        &self.defs
    }
}
