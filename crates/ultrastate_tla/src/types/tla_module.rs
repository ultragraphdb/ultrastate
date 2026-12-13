// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tla_tools_checker::load::{self, Library};
use tla_tools_resolve::{DefId, ModuleId, RootName, Spec};

use crate::{LoadError, Location};

/// A specification parsed and resolved by `tla-rs` without a model configuration, as SANY reads
/// it: what the subset check reads. Reading one does not set the process's string order, so a
/// process may read any number.
#[derive(Debug)]
pub struct TlaModule {
    spec: Arc<Spec>,
    root: PathBuf,
}

impl TlaModule {
    /// The module at `root`, with the modules it uses resolved from its folder and that folder's
    /// `lib/`.
    ///
    /// # Errors
    /// [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module.
    pub fn read(root: &Path) -> Result<Self, LoadError> {
        Self::read_with(root, &library_of(root))
    }

    /// The module at `root`, with the modules it uses resolved from beside it or from the folders
    /// `library`.
    ///
    /// # Errors
    /// [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module.
    pub fn read_with(root: &Path, library: &[PathBuf]) -> Result<Self, LoadError> {
        let read = load::load_spec(root, &Library::new(library))
            .map_err(|failure| LoadError::Load(failure.message))?;
        Ok(Self::from_spec(read.spec, root))
    }

    pub(crate) fn from_spec(spec: Spec, root: &Path) -> Self {
        Self {
            spec: Arc::new(spec),
            root: root.to_path_buf(),
        }
    }

    /// The resolved specification.
    #[must_use]
    pub fn spec(&self) -> &Spec {
        &self.spec
    }

    pub(crate) fn shared_spec(&self) -> Arc<Spec> {
        Arc::clone(&self.spec)
    }

    /// The root module's path.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The definition `name` visible at the root module's top level.
    #[must_use]
    pub fn definition(&self, name: &str) -> Option<DefId> {
        match self.spec.lookup(name) {
            Some(RootName::Def(def)) => Some(def),
            Some(RootName::Var(_) | RootName::Const(_)) | None => None,
        }
    }

    /// The name of the definition `def`.
    #[must_use]
    pub fn definition_name(&self, def: DefId) -> &str {
        self.spec.def(def).name.as_str()
    }

    /// Whether `def` is a definition of one of `tla-rs`'s standard modules.
    #[must_use]
    pub fn is_standard(&self, def: DefId) -> bool {
        self.module_info(self.spec.def(def).module)
            .is_some_and(|info| info.is_standard)
    }

    /// Where byte `offset` of module `module` stands.
    #[must_use]
    pub fn location(&self, module: ModuleId, offset: u32) -> Location {
        let Some(info) = self.module_info(module) else {
            return Location::new("?", 0, 0);
        };
        let source = &info.source;
        let end = usize::try_from(offset).map_or(source.len(), |offset| offset.min(source.len()));
        let before = source.get(..end).unwrap_or_default();
        let line = before.matches('\n').count() + 1;
        let column = before.rfind('\n').map_or(end, |newline| end - newline - 1) + 1;
        Location::new(info.name.as_str(), line, column)
    }

    /// Where the definition `def` stands.
    #[must_use]
    pub fn definition_location(&self, def: DefId) -> Location {
        let info = self.spec.def(def);
        self.location(info.module, info.span.start)
    }

    fn module_info(&self, module: ModuleId) -> Option<&tla_tools_resolve::ModuleInfo> {
        self.spec.modules.get(module.index())
    }
}

/// The folders a module's imports resolve from: its own and that folder's `lib/`.
pub(crate) fn library_of(root: &Path) -> [PathBuf; 2] {
    let folder = root.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let lib = folder.join("lib");
    [folder, lib]
}
