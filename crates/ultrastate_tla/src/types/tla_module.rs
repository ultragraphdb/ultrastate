// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tla_tools_checker::load::{self, Library};
use tla_tools_resolve::{DefId, Expr, ExprKind, ModuleId, RootName, Spec};

use crate::{LoadError, Location, SpecPaths};

/// A specification parsed and resolved by `tla-rs` without a model configuration, as SANY reads
/// it: what the subset check reads. Reading one does not set the process's string order, so a
/// process may read any number.
#[derive(Clone, Debug)]
pub struct TlaModule {
    spec: Arc<Spec>,
    root: PathBuf,
    is_machine: bool,
}

impl TlaModule {
    /// The module at `root`, with the modules it uses resolved from the folders of
    /// [`TlaModule::library_of`].
    ///
    /// # Errors
    /// [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module, and the errors of
    /// [`TlaModule::library_of`].
    pub fn read(root: &Path) -> Result<Self, LoadError> {
        Self::read_with(root, &Self::library_of(root)?)
    }

    /// The folders the modules that the module at `root` uses resolve from, in order: its own
    /// folder and that folder's `lib/`, then the `spec` and `lib` folders of the nearest
    /// [`SpecPaths`] above it, if there are any.
    ///
    /// # Errors
    /// [`LoadError::Paths`] when that file cannot be used.
    pub fn library_of(root: &Path) -> Result<Vec<PathBuf>, LoadError> {
        let folder = root.parent().unwrap_or(Path::new(""));
        let mut library = vec![folder.to_path_buf(), folder.join("lib")];
        if let Some(paths) = SpecPaths::find(root)? {
            library.extend([paths.spec().to_path_buf(), paths.lib().to_path_buf()]);
        }
        Ok(library)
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
            is_machine: false,
        }
    }

    /// The machine's model `spec` of the module at `root`: its first module is the one that makes
    /// the machine a model.
    pub(crate) fn from_machine(spec: Spec, root: &Path) -> Self {
        Self {
            is_machine: true,
            ..Self::from_spec(spec, root)
        }
    }

    /// Whether this is the model of a single state machine, whose first module no file holds.
    pub(crate) fn is_machine(&self) -> bool {
        self.is_machine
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

    /// The name and text of each module the specification holds that is not one of `tla-rs`'s
    /// standard modules, in the order `tla-rs` holds them. The module that makes a single state
    /// machine a model is not among them: no file holds it.
    #[must_use]
    pub fn sources(&self) -> Vec<(&str, &str)> {
        (self.spec.modules.iter())
            .skip(usize::from(self.is_machine))
            .filter(|info| !info.is_standard)
            .map(|info| (info.name.as_str(), &*info.source))
            .collect()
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

    /// Where byte `offset` of module `module` stands; line 0 and column 0 of a module `?` for a
    /// module the specification does not hold.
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

    /// Where `expr`, written in the body of `ctx`, stands. A reference an `INSTANCE` replaced
    /// with a definition, as `K` under `WITH K <- Nat`, stands at that substitution in the
    /// instancing module.
    pub(crate) fn expr_location(&self, ctx: DefId, expr: &Expr) -> Location {
        let module = self.spec.def(ctx).module;
        self.substitution_location(ctx, module, expr)
            .unwrap_or_else(|| self.location(module, expr.span.start))
    }

    /// The text of `expr`, written in the body of `ctx`, as the module writes it.
    pub(crate) fn written(&self, ctx: DefId, expr: &Expr) -> Option<&str> {
        self.text(self.spec.def(ctx).module, expr.span.start, expr.span.end)
    }

    /// Where the substitution stands that put the call `expr` where the module `module` writes
    /// another name, if an `INSTANCE` did.
    fn substitution_location(&self, ctx: DefId, module: ModuleId, expr: &Expr) -> Option<Location> {
        let ExprKind::Call { def, args, .. } = &expr.kind else {
            return None;
        };
        let written = self.text(module, expr.span.start, expr.span.end)?;
        let name = self.definition_name(*def);
        let is_identifier = written
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !args.is_empty() || written == name || !is_identifier {
            return None;
        }
        let (instancing, span) = self.spec.instance_spans.get(&ctx)?;
        let instance = self.text(*instancing, span.start, span.end)?;
        let offset = substitution_offset(instance, written)?;
        let offset = span.start + u32::try_from(offset).ok()?;
        Some(self.location(*instancing, offset))
    }

    /// The text of `expr`, which the module `module` writes.
    #[must_use]
    pub fn text_of(&self, module: ModuleId, expr: &Expr) -> Option<&str> {
        self.text(module, expr.span.start, expr.span.end)
    }

    /// The text of module `module` from byte `start` to byte `end`.
    fn text(&self, module: ModuleId, start: u32, end: u32) -> Option<&str> {
        let source = &self.module_info(module)?.source;
        source.get(usize::try_from(start).ok()?..usize::try_from(end).ok()?)
    }

    fn module_info(&self, module: ModuleId) -> Option<&tla_tools_resolve::ModuleInfo> {
        self.spec.modules.get(module.index())
    }
}

/// The byte offset in the text `instance` of the substitution `name <- ...`.
fn substitution_offset(instance: &str, name: &str) -> Option<usize> {
    instance.match_indices(name).find_map(|(offset, _)| {
        let before = instance.get(..offset)?.chars().next_back();
        let after = instance.get(offset + name.len()..)?.trim_start();
        let is_word = before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        (is_word && after.starts_with("<-")).then_some(offset)
    })
}
