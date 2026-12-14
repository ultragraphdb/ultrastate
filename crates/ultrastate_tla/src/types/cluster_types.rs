// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind, VarId};

use crate::utils::intersection::intersection;
use crate::utils::typer::Typer;
use crate::{ClusterVariable, Location, Refusal, SubsetError, TlaModel, TlaModule, TlaType};

/// The state variables of a cluster specification, each with the finite type its type invariant
/// `TypeOK` gives it, as `x \in T` or `x \subseteq T`, among `TypeOK`'s conjuncts and those of
/// the definitions without parameters it names as conjuncts, and the first such conjunct. A
/// variable typed twice takes the intersection of both types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterTypes {
    variables: Vec<ClusterVariable>,
}

impl ClusterTypes {
    /// The variables `model` declares, in declaration order.
    ///
    /// # Errors
    /// A [`SubsetError`] when `TypeOK` is missing, or gives a variable no type or two types
    /// without an intersection, or a type is not finite.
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
        conjuncts_of(module, def, body, &mut conjuncts, &mut vec![def]);
        let mut typer = Typer::new(model);
        let mut typed: Vec<(VarId, TlaType, Location)> = Vec::new();
        for (ctx, conjunct) in conjuncts {
            let Some((var, ty)) = variable_type(&mut typer, ctx, conjunct)? else {
                continue;
            };
            match typed.iter_mut().find(|(known, _, _)| *known == var) {
                Some((_, known, _)) => {
                    let Some(both) = intersection(known, &ty) else {
                        let name = module.spec().variables[var.index()].name.as_str();
                        let what =
                            format!("{name}, which TypeOK types twice without an intersection");
                        let location = module.expr_location(ctx, conjunct);
                        return Err(SubsetError::new(
                            Refusal::UnsupportedType(what),
                            Some(location),
                        ));
                    };
                    *known = both;
                }
                None => typed.push((var, ty, module.expr_location(ctx, conjunct))),
            }
        }
        let spec = module.spec();
        let mut variables = Vec::new();
        for (index, declaration) in spec.variables.iter().enumerate() {
            let name = declaration.name.as_str();
            let found = typed.iter().find(|(var, _, _)| var.index() == index);
            let Some((_, ty, at)) = found else {
                let location = module.location(declaration.module, declaration.span.start);
                return Err(SubsetError::new(
                    Refusal::UntypedVariable(name.to_owned()),
                    Some(location),
                ));
            };
            variables.push(ClusterVariable::new(name, ty.clone(), at.clone()));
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

/// The variable the conjunct `conjunct`, written in the body of `ctx`, types, and its type, if
/// it is `x \in T` or `x \subseteq T`.
fn variable_type(
    typer: &mut Typer<'_>,
    ctx: DefId,
    conjunct: &Expr,
) -> Result<Option<(VarId, TlaType)>, SubsetError> {
    let ExprKind::Builtin { op, args } = &conjunct.kind else {
        return Ok(None);
    };
    let [variable, set] = args.as_slice() else {
        return Ok(None);
    };
    let ExprKind::Var(var) = &variable.kind else {
        return Ok(None);
    };
    if matches!(op, Builtin::In) {
        return Ok(Some((*var, typer.set_type(ctx, set, None)?)));
    }
    if matches!(op, Builtin::SubsetEq) {
        let element = typer.set_type(ctx, set, None)?;
        return Ok(Some((*var, TlaType::Subset(Box::new(element)))));
    }
    Ok(None)
}

/// The conjuncts of `expr`, written in the body of `ctx`, each with the definition it is written
/// in: through bulleted and infix conjunctions, and into the module-level definitions without
/// parameters a conjunct names, each once along a path.
fn conjuncts_of<'e>(
    module: &'e TlaModule,
    ctx: DefId,
    expr: &'e Expr,
    out: &mut Vec<(DefId, &'e Expr)>,
    path: &mut Vec<DefId>,
) {
    if let ExprKind::And(items)
    | ExprKind::Builtin {
        op: Builtin::And,
        args: items,
    } = &expr.kind
    {
        for item in items {
            conjuncts_of(module, ctx, item, out, path);
        }
        return;
    }
    if let ExprKind::Call { def, args, .. } = &expr.kind
        && args.is_empty()
        && !module.is_standard(*def)
        && !path.contains(def)
    {
        let info = module.spec().def(*def);
        if let (DefBody::Expr(body), 0, true) = (&info.body, info.depth, info.params.is_empty()) {
            path.push(*def);
            conjuncts_of(module, *def, body, out, path);
            let _done = path.pop();
            return;
        }
    }
    out.push((ctx, expr));
}
