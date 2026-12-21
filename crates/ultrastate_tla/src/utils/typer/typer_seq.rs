// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr, ExprKind};

use super::Typer;
use crate::utils::{bounded_seq, resized};
use crate::{Refusal, SeqType, SubsetError, TlaType};

impl Typer<'_> {
    /// The type of `BSeq(S, n)`, the call `expr`: refused unless `BSeq` is `BoundedSeq`'s
    /// definition, which the configuration does not replace, and `n` a constant non-negative integer.
    pub(super) fn seq_type(&mut self, ctx: DefId, expr: &Expr) -> Result<TlaType, SubsetError> {
        let module = self.model.module();
        let ExprKind::Call { def, args, .. } = &expr.kind else {
            let refusal = Refusal::UnsupportedType("a BSeq that is not a call".to_owned());
            return Err(self.refuse(ctx, expr, refusal));
        };
        if let Some(line) = self.model.replacement_of(*def) {
            return Err(self.refuse(ctx, expr, Refusal::ReplacedBSeq(line)));
        }
        if !bounded_seq::is_canonical(module, *def) {
            let location = module.definition_location(*def);
            return Err(SubsetError::new(Refusal::RedefinedBSeq, Some(location)));
        }
        let [set, capacity] = args.as_slice() else {
            let refusal = Refusal::UnsupportedType("BSeq without two arguments".to_owned());
            return Err(self.refuse(ctx, expr, refusal));
        };
        let element = self.set_type(ctx, set, None)?;
        let capacity = self.capacity(ctx, capacity)?;
        Ok(TlaType::Seq(SeqType::new(element, capacity)))
    }

    /// The value of the capacity `expr` of a `BSeq`.
    fn capacity(&self, ctx: DefId, expr: &Expr) -> Result<usize, SubsetError> {
        let module = self.model.module();
        let refuse = || {
            let written = module.written(ctx, expr).unwrap_or("?").to_owned();
            self.refuse(ctx, expr, Refusal::SeqCapacity(written))
        };
        if !bounded_seq::is_constant(module, expr) {
            return Err(refuse());
        }
        resized::refuse(self.model, ctx, expr).map_err(|why| {
            let written = module.written(ctx, expr).unwrap_or("?");
            let refusal = Refusal::UnsupportedType(format!("BSeq of capacity {written}: {why}"));
            self.refuse(ctx, expr, refusal)
        })?;
        let value = self.eval(ctx, expr).map_err(|_| refuse())?;
        value
            .as_int()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(refuse)
    }
}
