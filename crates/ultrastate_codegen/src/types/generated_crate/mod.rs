// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod generated_crate_files;

use std::path::{Path, PathBuf};

use crate::{CrateSubject, FnItem, GeneratedCluster, TypeDef, TypeItem};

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
    int_type: String,
    set_type: String,
    cluster: Option<GeneratedCluster>,
    defs: Vec<TypeDef>,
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
    /// The storage types of `Int` and `Set`.
    pub storage: (String, String),
    /// The cluster, when the root specification is one.
    pub cluster: Option<GeneratedCluster>,
    /// The definitions of the types, the cluster's included.
    pub defs: Vec<TypeDef>,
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
            int_type: items.storage.0,
            set_type: items.storage.1,
            cluster: items.cluster,
            defs: items.defs,
        }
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

    /// Whether the crate is laid out one module per type and arm.
    #[must_use]
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// The storage type of `Int`: `i8`, `i16` or `i32`.
    #[must_use]
    pub fn int_type(&self) -> &str {
        &self.int_type
    }

    /// The storage type of `Set`: `u8`, `u16`, `u32` or `u64`.
    #[must_use]
    pub fn set_type(&self) -> &str {
        &self.set_type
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
