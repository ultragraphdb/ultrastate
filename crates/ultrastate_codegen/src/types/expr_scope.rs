// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_resolve::DefId;

use crate::RustType;

/// The names an expression of a cluster is printed among: the definition's parameters by slot,
/// its `LET` definitions bound to locals, the state variables by index with the code that
/// reads each, and the other locals in scope, each a name no new local takes.
pub(crate) struct ExprScope {
    /// The parameters, by slot: the local and its type.
    pub params: Vec<(String, RustType)>,
    /// The `LET` definitions bound to a local: the definition, the local and its type.
    pub lets: Vec<(DefId, String, RustType)>,
    /// The state variables, by index: the code that reads one and its type.
    pub vars: HashMap<usize, (String, RustType)>,
    /// Other locals in scope.
    pub locals: Vec<String>,
}

impl ExprScope {
    /// The parameters, by slot.
    pub(crate) fn params(&self) -> &[(String, RustType)] {
        &self.params
    }

    /// The `LET` definitions bound to a local.
    pub(crate) fn lets(&self) -> &[(DefId, String, RustType)] {
        &self.lets
    }

    /// The state variables, by index.
    pub(crate) fn vars(&self) -> &HashMap<usize, (String, RustType)> {
        &self.vars
    }

    /// Every local in scope.
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        let params = self.params.iter().map(|(name, _)| name.as_str());
        let lets = self.lets.iter().map(|(_, name, _)| name.as_str());
        params
            .chain(lets)
            .chain(self.locals.iter().map(String::as_str))
    }
}

#[cfg(test)]
#[path = "../../tests/types/expr_scope_tests.rs"]
mod expr_scope_tests;
