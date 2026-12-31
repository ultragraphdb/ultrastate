// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod assumptions;
mod ast;
mod ast_items;
mod lexer;
mod parser;
mod parser_decode;
mod process;
mod tool;

use std::path::Path;

pub use ast::{Arg, AstTerm, Binder, MatchBranch};
pub use ast_items::{
    PrintedDef, PrintedField, PrintedInductive, PrintedRecord, PrintedSpec, PrintedVariant,
};
pub use tool::RocqTool;

use crate::{CoreList, RustGenError};
use assumptions::check_assumptions;
use process::{load_reachable, locate_spec, WorkDir};

/// Reads Rocq-printed specifications via pinned `rocq` without parsing raw `.v` files.
pub struct RocqReader {
    tool: RocqTool,
}

impl RocqReader {
    /// Creates a reader using the resolved pinned `rocq` tool.
    #[must_use]
    pub const fn new(tool: RocqTool) -> Self {
        Self { tool }
    }

    /// Reads `<rocq_folder>/Spec.v` (or `out/Spec.v`), loads all definitions transitively
    /// reachable from the core root set, and proves `@Assumptions <instance>`.
    ///
    /// # Errors
    /// Returns [`RustGenError`] if Rocq compilation fails, any reachable item is opaque,
    /// axiomatized, or truncated, or `Assumptions` cannot be proved at `core_list`'s instance.
    pub fn read_spec(
        &self,
        rocq_folder: &Path,
        core_list: &CoreList,
    ) -> Result<PrintedSpec, RustGenError> {
        let spec_path = locate_spec(rocq_folder)?;
        let work = WorkDir::create(&self.tool, &spec_path)?;
        work.compile_base(&self.tool)?;
        let spec = load_reachable(&work, &self.tool)?;
        check_assumptions(&work, &self.tool, core_list, &spec)?;
        Ok(spec)
    }

    /// Reads a specification without checking `Assumptions` (used by unit tests inspecting
    /// printed syntax or invalid constructs).
    ///
    /// # Errors
    /// Returns [`RustGenError`] if Rocq compilation fails or printing reports an error.
    pub fn read_spec_unchecked(&self, rocq_folder: &Path) -> Result<PrintedSpec, RustGenError> {
        let spec_path = locate_spec(rocq_folder)?;
        let work = WorkDir::create(&self.tool, &spec_path)?;
        work.compile_base(&self.tool)?;
        load_reachable(&work, &self.tool)
    }
}
