// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefId, Expr};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::types::expr_scope::ExprScope;
use crate::utils::code::bare;
use crate::utils::tidy::tidy;
use crate::{GenError, RustType};

impl Printer<'_> {
    /// `expr`, written in the definition `ctx`, printed as an expression in `scope`, for the
    /// type `want` when one is given. The operators it calls are printed as functions. When the
    /// printer refuses `expr`, nothing it printed for it stays.
    ///
    /// # Errors
    /// The first construct the printer refuses, or a [`GenError::Range`] for an integer that may
    /// leave `i32`.
    pub(crate) fn print_scoped(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        scope: &ExprScope,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let saved = self.checkpoint();
        let taken: HashSet<String> = scope.names().map(str::to_owned).collect();
        let saved_used = std::mem::replace(&mut self.used, taken);
        let saved_taken = std::mem::take(&mut self.taken);
        let saved_open = std::mem::take(&mut self.open);
        let hidden = self.calls_in(expr);
        let saved_hidden = std::mem::replace(&mut self.hidden, hidden);
        let mut env = Env::new(self.spec().def(ctx).module);
        for (slot, (name, ty)) in scope.params().iter().enumerate() {
            env.bind(slot, name.clone(), ty.clone());
        }
        for (def, name, ty) in scope.lets() {
            env.bind_let((*def, env.cur), name.clone(), ty.clone());
        }
        env.vars = scope.vars().clone();
        let printed = self.ex(ctx, expr, &mut env, want);
        self.used = saved_used;
        self.taken = saved_taken;
        self.open = saved_open;
        self.hidden = saved_hidden;
        match printed {
            Ok((code, ty)) => Ok((tidy(&bare(&code))?, ty)),
            Err(error) => {
                self.rollback(saved);
                Err(error)
            }
        }
    }
}
