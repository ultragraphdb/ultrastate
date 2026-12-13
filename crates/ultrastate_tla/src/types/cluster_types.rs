// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefBody, Expr, ExprKind, VarId};

use crate::utils::typer::Typer;
use crate::{ClusterVariable, Refusal, SubsetError, TlaModel, TlaType};

/// The state variables of a cluster specification, each with the finite type its type invariant
/// `TypeOK` gives it, as `x \in T` or `x \subseteq T`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterTypes {
    variables: Vec<ClusterVariable>,
}

impl ClusterTypes {
    /// The variables `model` declares, in declaration order.
    ///
    /// # Errors
    /// A [`SubsetError`] when `TypeOK` is missing, or gives a variable no type, or a type is not
    /// finite.
    pub fn read(model: &TlaModel) -> Result<Self, SubsetError> {
        let module = model.module();
        let Some(def) = module.definition("TypeOK") else {
            return Err(SubsetError::new(
                Refusal::MissingDefinition("TypeOK".to_owned()),
                None,
            ));
        };
        let DefBody::Expr(body) = &module.spec().def(def).body else {
            let refusal = Refusal::UnsupportedType("TypeOK, a function definition".to_owned());
            return Err(SubsetError::new(
                refusal,
                Some(module.definition_location(def)),
            ));
        };
        let mut conjuncts = Vec::new();
        conjuncts_of(body, &mut conjuncts);
        let mut typer = Typer::new(model);
        let mut typed: Vec<(VarId, TlaType)> = Vec::new();
        for conjunct in conjuncts {
            let ExprKind::Builtin { op, args } = &conjunct.kind else {
                continue;
            };
            let [variable, set] = args.as_slice() else {
                continue;
            };
            let ExprKind::Var(var) = &variable.kind else {
                continue;
            };
            if matches!(op, Builtin::In) {
                typed.push((*var, typer.set_type(def, set, None)?));
            } else if matches!(op, Builtin::SubsetEq) {
                let element = typer.set_type(def, set, None)?;
                typed.push((*var, TlaType::Subset(Box::new(element))));
            }
        }
        let spec = module.spec();
        let mut variables = Vec::new();
        for (index, declaration) in spec.variables.iter().enumerate() {
            let name = declaration.name.as_str();
            let ty = typed
                .iter()
                .find(|(var, _)| var.index() == index)
                .map(|(_, ty)| ty.clone());
            let Some(ty) = ty else {
                let location = module.location(declaration.module, declaration.span.start);
                return Err(SubsetError::new(
                    Refusal::UntypedVariable(name.to_owned()),
                    Some(location),
                ));
            };
            variables.push(ClusterVariable::new(name, ty));
        }
        Ok(Self { variables })
    }

    /// The variables, in declaration order.
    #[must_use]
    pub fn variables(&self) -> &[ClusterVariable] {
        &self.variables
    }

    /// The variable `name`.
    #[must_use]
    pub fn variable(&self, name: &str) -> Option<&ClusterVariable> {
        self.variables
            .iter()
            .find(|variable| variable.name() == name)
    }
}

/// The conjuncts of `expr`, through bulleted and infix conjunctions.
fn conjuncts_of<'e>(expr: &'e Expr, out: &mut Vec<&'e Expr>) {
    if let ExprKind::And(items)
    | ExprKind::Builtin {
        op: Builtin::And,
        args: items,
    } = &expr.kind
    {
        for item in items {
            conjuncts_of(item, out);
        }
    } else {
        out.push(expr);
    }
}
