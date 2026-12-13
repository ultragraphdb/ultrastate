// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::{Evaluator, Frames, SpecExpr, Value};
use tla_tools_resolve::{DefId, Expr};

/// Evaluates an expression written in the body of `Step(s, e)` with `s` and `e` bound, and
/// the slots from `extra` on bound to the values that replace abstracted calls.
pub(crate) struct ArmEvaluator {
    evaluator: Evaluator,
    frames: Frames,
    expr: SpecExpr,
    extra: usize,
}

impl ArmEvaluator {
    /// The evaluator of `expr`, a part of the body of `step` in `evaluator`'s specification,
    /// with the abstracted values from slot `extra` on; `None` if `expr` is not part of it.
    pub(crate) fn new(
        evaluator: &Evaluator,
        step: DefId,
        expr: &Expr,
        extra: usize,
    ) -> Option<Self> {
        let expr = evaluator.spec_expr(step, expr)?;
        Some(Self {
            frames: evaluator.module_frames(step),
            evaluator: evaluator.clone(),
            expr,
            extra,
        })
    }

    /// `Step`'s frames with `s` bound to `node` and the abstracted slots to `values`.
    pub(crate) fn bind(&self, node: &Value, values: &[Value]) -> Frames {
        let mut frames = self.evaluator.bind(&self.frames, 0, node.clone());
        for (offset, value) in values.iter().enumerate() {
            frames = self
                .evaluator
                .bind(&frames, self.extra + offset, value.clone());
        }
        frames
    }

    /// The value of the expression in `frames`, with `e` bound to `event` if given.
    ///
    /// # Errors
    /// `tla-rs`'s message when the evaluation fails.
    pub(crate) fn eval(&self, frames: &Frames, event: Option<&Value>) -> Result<Value, String> {
        let result = match event {
            Some(event) => {
                let frames = self.evaluator.bind(frames, 1, event.clone());
                self.evaluator.eval_in(&frames, &self.expr, None, None)
            }
            None => self.evaluator.eval_in(frames, &self.expr, None, None),
        };
        result.map_err(|error| error.message)
    }
}
