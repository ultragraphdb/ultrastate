// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What `tla-rs` evaluates over a model. In a model with sizes, an expression that reads a resized
//! constant is refused: `tla-rs` holds the constants of the configuration alone.

use tla_tools_eval::{Frames, SpecExpr, Value};
use tla_tools_resolve::{DefId, Expr};

use crate::TlaModel;
use crate::utils::frame_reads::reads_outside;
use crate::utils::resized;
use crate::utils::unbound_read::{UnboundRead, unbound_read};

impl TlaModel {
    /// The value of the definition `def`, which takes no parameters.
    ///
    /// # Errors
    /// `tla-rs`'s message when the evaluation fails; a message that names the constant and where it
    /// is read when `def` reads a resized one.
    pub fn eval_definition(&self, def: DefId) -> Result<Value, String> {
        resized::refuse_definition(self, def)?;
        self.evaluator
            .eval_def(def, None)
            .map_err(|error| error.message)
    }

    /// The value of `expr`, written in the body of the definition `def`, which must not read
    /// what only a call of `def` binds: a parameter of `def`, a variable bound around `expr`,
    /// or a frame around `def`'s own. `def` may be defined inside another definition, as a `LET`
    /// definition is.
    ///
    /// # Errors
    /// A message when `expr` is not part of `def`; when it reads a parameter of `def` or a
    /// variable bound around it, naming it as the module writes it; when it applies a `LET`
    /// definition, a `LAMBDA` or an operator of a parameterized `INSTANCE`, which read the
    /// frame they are written in; when `def` is defined inside another definition and `expr`
    /// reads its locals; when it reads a resized constant, naming it; `tla-rs`'s message when the
    /// evaluation fails.
    pub fn eval_in(&self, def: DefId, expr: &Expr) -> Result<Value, String> {
        resized::refuse(self, def, expr)?;
        let handle = self.handle(def, expr)?;
        let info = self.module.spec().def(def);
        if reads_outside(expr) {
            return Err(if info.depth > 0 {
                format!(
                    "{} is defined inside another definition, whose locals the expression reads",
                    info.name
                )
            } else {
                format!(
                    "the expression applies a LET definition, LAMBDA or instance operator of {}, \
                     which reads its frame",
                    info.name
                )
            });
        }
        if let Some(read) = unbound_read(expr, info.params.len()) {
            let (local, what, outside) = match read {
                UnboundRead::Parameter(local) => (local, "a parameter of", "a call"),
                UnboundRead::Variable(local) => {
                    (local, "a variable bound around it in", "its binder")
                }
            };
            let written = self.module.written(def, local).unwrap_or("a local");
            return Err(format!(
                "the expression reads `{written}`, {what} {}, which has no value outside {outside}",
                info.name
            ));
        }
        self.evaluator
            .eval_in(&self.evaluator.module_frames(def), &handle, None, None)
            .map_err(|error| error.message)
    }

    /// The frame of the module-level definition `def`, with no parameter bound.
    pub(crate) fn module_frames(&self, def: DefId) -> Result<Frames, String> {
        let info = self.module.spec().def(def);
        if info.depth > 0 {
            return Err(format!(
                "{} is defined inside another definition",
                info.name
            ));
        }
        Ok(self.evaluator.module_frames(def))
    }

    /// The frames of the definition `def` applied by the call `call`, written in the body of
    /// `ctx`, whose frames are `caller`.
    pub(crate) fn call_frames(
        &self,
        caller: &Frames,
        ctx: DefId,
        call: &Expr,
        def: DefId,
    ) -> Result<Frames, String> {
        resized::refuse(self, ctx, call)?;
        let handle = self.handle(ctx, call)?;
        self.evaluator
            .call_frames(caller, &handle, def)
            .map_err(|error| error.message)
    }

    /// The value of `expr`, written in the body of `ctx`, in `ctx`'s frames `frames`.
    pub(crate) fn eval_with(
        &self,
        frames: &Frames,
        ctx: DefId,
        expr: &Expr,
    ) -> Result<Value, String> {
        resized::refuse(self, ctx, expr)?;
        let handle = self.handle(ctx, expr)?;
        self.evaluator
            .eval_in(frames, &handle, None, None)
            .map_err(|error| error.message)
    }

    fn handle(&self, def: DefId, expr: &Expr) -> Result<SpecExpr, String> {
        self.evaluator.spec_expr(def, expr).ok_or_else(|| {
            format!(
                "the expression is not part of {}",
                self.module.definition_name(def)
            )
        })
    }
}
