// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind, VarId};
use ultrastate_tla::ClusterShape;

use super::Variable;
use crate::RocqError;
use crate::types::ir::{Set, Term, Ty, UnionTy};
use crate::types::reader::{Frame, Reader, Value};

/// Gives `reader` the type of each state variable, from the conjuncts `x \in S` and
/// `x \subseteq S` of `TypeOK`.
pub(super) fn read_types(reader: &mut Reader<'_>) -> Result<(), RocqError> {
    let def = reader.named("TypeOK")?;
    let frame = Frame::new(
        def,
        reader.module.spec().def(def).frame_size,
        Vec::new(),
        None,
    );
    let mut types: Vec<Option<Ty>> = vec![None; reader.module.spec().variables.len()];
    for conjunct in conjuncts(reader.body(def)?) {
        let ExprKind::Builtin {
            op: op @ (Builtin::In | Builtin::SubsetEq),
            args,
        } = &conjunct.kind
        else {
            continue;
        };
        let [
            Expr {
                kind: ExprKind::Var(id),
                ..
            },
            set,
        ] = args.as_slice()
        else {
            continue;
        };
        let set = reader.set(set, &frame)?;
        let ty = if *op == Builtin::SubsetEq {
            Ty::SetOf(Box::new(set.element()))
        } else {
            held_type(&set)
        };
        if holds_function_set(reader, &ty) {
            let what = "a state variable that holds a set of functions or of sets";
            return Err(reader.refuse(&frame, conjunct, what));
        }
        types[id.index()] = Some(ty);
    }
    let declared = reader.module.spec().variables.iter().zip(types);
    let mut variables = Vec::new();
    for (variable, ty) in declared {
        let written = variable.name.as_str();
        let Some(ty) = ty else {
            let what = format!(
                "the variable {written}, for which TypeOK has no conjunct {written} \\in S"
            );
            return Err(reader.refuse_def(def, &what));
        };
        variables.push((reader.names.global(written, &format!("{written}_var")), ty));
    }
    reader.variables = variables;
    Ok(())
}

/// Whether a value of the type `ty` holds a set whose elements hold functions, which a predicate
/// on them would tell apart where TLA+ does not.
fn holds_function_set(reader: &Reader<'_>, ty: &Ty) -> bool {
    match ty {
        Ty::SetOf(element) => reader.schema.has_function(element),
        Ty::Fun(_, to) => holds_function_set(reader, to),
        Ty::Int
        | Ty::Bool
        | Ty::Str
        | Ty::Enum(_)
        | Ty::Record(_)
        | Ty::Union(_)
        | Ty::Out
        | Ty::Subset(_)
        | Ty::Seq(_)
        | Ty::Table(_)
        | Ty::Empty
        | Ty::Tuple(_) => false,
    }
}

/// The type of a state variable that holds an element of `set`: a subset in it is a set of the
/// state.
fn held_type(set: &Set) -> Ty {
    if let Set::Subsets(base) = set {
        return Ty::SetOf(Box::new(base.element()));
    }
    if let Set::Functions(domain, to) = set {
        return Ty::Fun(domain.clone(), Box::new(held_type(to)));
    }
    set.element()
}

fn conjuncts(expr: &Expr) -> Vec<&Expr> {
    if let ExprKind::And(items) = &expr.kind {
        return items.iter().flat_map(conjuncts).collect();
    }
    if let ExprKind::Builtin {
        op: Builtin::And,
        args,
    } = &expr.kind
    {
        return args.iter().flat_map(conjuncts).collect();
    }
    vec![expr]
}

/// The state variables with their values under `Init` and under the action of `shape`.
pub(super) fn read_variables(
    reader: &mut Reader<'_>,
    shape: &ClusterShape<'_>,
) -> Result<Vec<Variable>, RocqError> {
    let mut variables = Vec::new();
    for (id, initial) in shape.initial() {
        let Some((name, ty)) = reader.variables.get(id.index()).cloned() else {
            return Err(reader.refuse_def(shape.init(), "a variable that no module declares"));
        };
        let _outer = reader.names.begin();
        for taken in ["p", "e", "r", "x"] {
            let _reserved = reader.names.local(taken);
        }
        let (mut indices, mut domains, mut held) = (Vec::new(), Vec::new(), ty.clone());
        while let Ty::Fun(domain, to) = held {
            indices.push(reader.names.local("q"));
            domains.push(*domain);
            held = *to;
        }
        let at: Vec<Term> = indices.iter().map(|index| Term::name(index)).collect();
        let frame = Frame::new(shape.init(), 0, Vec::new(), None);
        let initial = reader.whole(|reader| reader.at(initial, &frame, &at, &ty))?;
        let update = updated(reader, shape, *id, &at, &ty)?;
        variables.push(Variable {
            name,
            ty,
            indices,
            domains,
            held,
            initial,
            update,
        });
    }
    Ok(variables)
}

/// The value that the action gives the variable `id` at the indices `at`, if it is a history
/// variable.
fn updated(
    reader: &mut Reader<'_>,
    shape: &ClusterShape<'_>,
    id: VarId,
    at: &[Term],
    ty: &Ty,
) -> Result<Option<Value>, RocqError> {
    let Some((_, expr)) = shape.history().iter().find(|(known, _)| *known == id) else {
        return Ok(None);
    };
    let frame = action_frame(reader, shape.action());
    let _former = reader
        .known
        .insert(shape.result(), Value::Term(Term::name("r"), Ty::Out));
    reader
        .whole(|reader| reader.at(expr, &frame, at, ty))
        .map(Some)
}

/// The frame of the action, whose parameters are the node `p` and the event `e`.
fn action_frame(reader: &Reader<'_>, action: DefId) -> Frame {
    let node = Value::Term(Term::name("p"), Ty::Int);
    let event = Value::Term(Term::name("e"), Ty::Union(UnionTy::Event));
    Frame::new(
        action,
        reader.module.spec().def(action).frame_size,
        vec![node, event],
        None,
    )
}
