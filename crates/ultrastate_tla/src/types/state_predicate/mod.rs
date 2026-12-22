// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod state_predicate_parts;

use std::sync::Arc;

use tla_tools_eval::{Evaluator, Value};
use tla_tools_resolve::{DefBody, DefId};

use crate::{OracleError, TlaModel};

/// A definition without parameters that is true or false in a state, with each of its conjuncts
/// as a predicate of its own.
///
/// A conjunct is the definition with one operand left of each `/\` on the way to it: within the
/// body of `\A`, after `=>`, and within the definitions applied there. `\A x \in S : A => B /\ C`
/// so has the conjuncts `\A x \in S : A => B` and `\A x \in S : A => C`.
#[derive(Clone)]
pub struct StatePredicate {
    text: String,
    def: DefId,
    evaluator: Evaluator,
    conjuncts: Vec<StatePredicate>,
}

impl StatePredicate {
    /// The definition `name` of `model`'s root module.
    ///
    /// # Errors
    /// [`OracleError::Missing`] without such a definition; [`OracleError::NotApplicable`] for one
    /// that takes parameters or is a function definition.
    pub fn new(model: &TlaModel, name: &str) -> Result<Self, OracleError> {
        let module = model.module();
        let def = module
            .definition(name)
            .ok_or_else(|| OracleError::Missing(name.to_owned()))?;
        let info = module.spec().def(def);
        let (DefBody::Expr(body), true) = (&info.body, info.params.is_empty()) else {
            return Err(OracleError::NotApplicable {
                definition: name.to_owned(),
                reason: "it takes parameters".to_owned(),
            });
        };
        let parts = state_predicate_parts::parts(model, def, body, &mut vec![def]);
        let mut conjuncts = Vec::new();
        if parts.len() > 1 {
            for part in parts {
                let mut spec = module.spec().clone();
                for (changed, expr) in part.bodies.into_iter().chain([(def, part.expr)]) {
                    if let Some(definition) = spec.defs.get_mut(changed.index()) {
                        definition.body = DefBody::Expr(expr);
                    }
                }
                conjuncts.push(Self {
                    text: part.text,
                    def,
                    evaluator: model.evaluator_over(Arc::new(spec)),
                    conjuncts: Vec::new(),
                });
            }
        }
        Ok(Self {
            text: name.to_owned(),
            def,
            evaluator: model.evaluator().clone(),
            conjuncts,
        })
    }

    /// The name of the definition, or the conjunct as the module writes it.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The conjuncts, where there is more than one.
    #[must_use]
    pub fn conjuncts(&self) -> &[Self] {
        &self.conjuncts
    }

    /// Whether the predicate is true in `state`, which holds one value for each variable of the
    /// model.
    ///
    /// # Errors
    /// [`OracleError::Evaluation`] when it does not evaluate to a truth value.
    pub fn holds(&self, state: &Arc<[Value]>) -> Result<bool, OracleError> {
        let failed = |message: String| OracleError::Evaluation {
            definition: self.text.clone(),
            arguments: state.iter().map(ToString::to_string).collect(),
            message,
        };
        let value = self
            .evaluator
            .eval_def(self.def, Some(state))
            .map_err(|error| failed(error.to_string()))?;
        value
            .as_bool()
            .ok_or_else(|| failed(format!("{value} is no truth value")))
    }
}
