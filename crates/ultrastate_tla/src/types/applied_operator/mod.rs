// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod bound_operator;

use tla_tools_eval::{Evaluator, Frames, SpecExpr, Value};
use tla_tools_resolve::DefBody;

use crate::{OracleError, TlaModel};

pub(crate) use bound_operator::BoundOperator;

/// A module-level operator applied to values: its body evaluated in a frame of the operator
/// whose first slots hold the arguments, in order. `tla-rs` binds a call's arguments the same
/// way (`Evaluator::call_frames`), and a frame's first slots are its definition's parameters
/// (`Def::frame_size`).
pub(crate) struct AppliedOperator {
    name: String,
    arity: usize,
    evaluator: Evaluator,
    frames: Frames,
    body: SpecExpr,
}

impl AppliedOperator {
    /// The operator `name` of `model`.
    ///
    /// # Errors
    /// - [`OracleError::Missing`] when the root module does not define `name`;
    /// - [`OracleError::NotApplicable`] when `name` is a definition of a standard module, one
    ///   the configuration replaces, a function definition, or takes an operator parameter.
    pub(crate) fn new(model: &TlaModel, name: &str) -> Result<Self, OracleError> {
        let module = model.module();
        let def = module
            .definition(name)
            .ok_or_else(|| OracleError::Missing(name.to_owned()))?;
        let refuse = |reason: &str| OracleError::NotApplicable {
            definition: name.to_owned(),
            reason: reason.to_owned(),
        };
        let info = module.spec().def(def);
        if module.is_standard(def) {
            return Err(refuse("it is a definition of a standard module"));
        }
        if model.override_of(def).is_some() {
            return Err(refuse("the configuration replaces it"));
        }
        if info.params.iter().any(|arity| *arity > 0) {
            return Err(refuse("it takes an operator parameter"));
        }
        let DefBody::Expr(body) = &info.body else {
            return Err(refuse("it is a function definition"));
        };
        let evaluator = model.evaluator().clone();
        let body = evaluator
            .spec_expr(def, body)
            .ok_or_else(|| refuse("its body is not part of the model"))?;
        Ok(Self {
            name: name.to_owned(),
            arity: info.params.len(),
            frames: evaluator.module_frames(def),
            evaluator,
            body,
        })
    }

    /// The operator, refused unless it takes `arity` parameters.
    ///
    /// # Errors
    /// [`OracleError::Arity`] when it takes another number.
    pub(crate) fn with_arity(self, arity: usize) -> Result<Self, OracleError> {
        if self.arity != arity {
            return Err(OracleError::Arity {
                definition: self.name,
                expected: arity,
                found: self.arity,
            });
        }
        Ok(self)
    }

    /// The operator's value on `args`.
    ///
    /// # Errors
    /// - [`OracleError::Arity`] when the operator takes another number of parameters;
    /// - [`OracleError::Evaluation`] when `tla-rs` fails to evaluate it.
    pub(crate) fn apply(&self, args: &[Value]) -> Result<Value, OracleError> {
        if args.len() != self.arity {
            return Err(OracleError::Arity {
                definition: self.name.clone(),
                expected: self.arity,
                found: args.len(),
            });
        }
        let frames = args
            .iter()
            .enumerate()
            .fold(self.frames.clone(), |frames, (slot, arg)| {
                self.evaluator.bind(&frames, slot, arg.clone())
            });
        self.value_in(&frames, args)
    }

    /// The operator of two parameters with the first bound to `first`.
    ///
    /// # Errors
    /// [`OracleError::Arity`] when the operator takes another number of parameters.
    pub(crate) fn bound(&self, first: &Value) -> Result<BoundOperator<'_>, OracleError> {
        if self.arity != 2 {
            return Err(OracleError::Arity {
                definition: self.name.clone(),
                expected: self.arity,
                found: 2,
            });
        }
        Ok(BoundOperator {
            operator: self,
            frames: self.evaluator.bind(&self.frames, 0, first.clone()),
            first: first.clone(),
        })
    }

    /// The operator's value in `frames`, which bind `args`.
    fn value_in(&self, frames: &Frames, args: &[Value]) -> Result<Value, OracleError> {
        self.evaluator
            .eval_in(frames, &self.body, None, None)
            .map_err(|error| OracleError::Evaluation {
                definition: self.name.clone(),
                arguments: args.iter().map(ToString::to_string).collect(),
                message: error.to_string(),
            })
    }
}
