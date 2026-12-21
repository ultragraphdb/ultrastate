// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use syn::{
    Block, Expr, FieldPat, Fields, ImplItem, ImplItemFn, Item, ItemEnum, ItemFn, ItemImpl, Member,
    Pat, Path, ReturnType, Stmt, Type,
};

/// The names of the fields of each struct, by its name, and of each variant, as `Enum::Variant`.
pub(super) type Shapes = HashMap<String, Vec<String>>;

/// Adds the fields of `item`, a struct or an enum; `Err` with the name of one already known.
pub(super) fn add_shapes(shapes: &mut Shapes, item: &Item) -> Result<(), String> {
    let mut add = |name: String, fields: &Fields| match shapes.insert(name.clone(), names(fields)) {
        None => Ok(()),
        Some(_) => Err(name),
    };
    match item {
        Item::Struct(found) => add(found.ident.to_string(), &found.fields),
        Item::Enum(ItemEnum {
            ident, variants, ..
        }) => {
            add(ident.to_string(), &Fields::Unit)?;
            (variants.iter()).try_for_each(|v| add(format!("{ident}::{}", v.ident), &v.fields))
        }
        _ => Ok(()),
    }
}

/// The names of `fields`, the position of one without.
fn names(fields: &Fields) -> Vec<String> {
    (fields.iter().enumerate())
        .map(|(at, field)| {
            field
                .ident
                .as_ref()
                .map_or(at.to_string(), ToString::to_string)
        })
        .collect()
}

/// The first method of `methods` that has the name of a field of its type but does not give that
/// field alone, or is named `case` and does not give the one field of its type; or the conversion
/// that changes a variant or a field.
///
/// `widens` says that the function `widen` gives the integer it takes.
pub(super) fn unfaithful(shapes: &Shapes, widens: bool, methods: &ItemImpl) -> Option<String> {
    let Type::Path(of) = &*methods.self_ty else {
        return None;
    };
    let name = of.path.get_ident()?.to_string();
    let fields = shapes.get(&name).map_or(&[][..], Vec::as_slice);
    let functions = methods.items.iter().filter_map(|item| match item {
        ImplItem::Fn(method) => Some(method),
        _ => None,
    });
    let converts = matches!(&methods.trait_, Some((_, path, _)) if !path.segments.last()
        .is_some_and(|last| last.ident == "Debug"));
    for method in functions {
        let called = method.sig.ident.to_string();
        let faithful = if converts {
            keeps_every_case(&method.block, &name)
        } else if called == "case" {
            gives(method, "0", widens)
        } else {
            !fields.contains(&called) || gives(method, &called, widens)
        };
        if !faithful {
            return Some(format!("{name}::{called}"));
        }
    }
    None
}

/// The one expression of `block`.
fn only(block: &Block) -> Option<&Expr> {
    match block.stmts.as_slice() {
        [Stmt::Expr(Expr::Block(inner), None)] => only(&inner.block),
        [Stmt::Expr(expr, None)] => Some(expr),
        _ => None,
    }
}

/// The one function a core that computes in `i64` reads a field through.
const WIDEN: &str = r"
fn widen(x: Int) -> i64 {
    i64::try_from(u128::from(x)).unwrap_or(i64::MAX)
}
";

/// Whether `function` is [`WIDEN`], whatever its visibility and documentation.
pub(super) fn gives_its_argument(function: &ItemFn) -> bool {
    syn::parse_str::<ItemFn>(WIDEN)
        .is_ok_and(|widen| function.sig == widen.sig && function.block == widen.block)
}

/// Whether `method` gives an integer of the type `name`.
fn returns(method: &ImplItemFn, name: &str) -> bool {
    matches!(&method.sig.output, ReturnType::Type(_, of)
        if matches!(&**of, Type::Path(path) if path.path.is_ident(name)))
}

/// Whether `method` takes `self` alone and its body is `self.field`, `&self.field`,
/// `i32::from(self.field)`, or in a method that gives an `i64` `i64::from(self.field)` or, if
/// `widens`, `widen(self.field)`.
fn gives(method: &ImplItemFn, field: &str, widens: bool) -> bool {
    let is_field = |expr: &Expr| match expr {
        Expr::Field(access) => {
            let named = match &access.member {
                Member::Named(name) => name == field,
                Member::Unnamed(at) => at.index.to_string() == field,
            };
            named && matches!(&*access.base, Expr::Path(base) if base.path.is_ident("self"))
        }
        _ => false,
    };
    let alone = method.sig.inputs.len() == 1 && method.sig.receiver().is_some();
    alone
        && only(&method.block).is_some_and(|body| match body {
            Expr::Call(call) => {
                let converts = |callee: &Path| {
                    let is = |path: &[&str]| {
                        let parts = callee.segments.iter().map(|part| part.ident.to_string());
                        parts.eq(path.iter().copied())
                    };
                    let wide = is(&["i64", "from"]) || (widens && is(&["widen"]));
                    is(&["i32", "from"]) || (wide && returns(method, "i64"))
                };
                let kept = matches!(&*call.func, Expr::Path(callee) if converts(&callee.path));
                kept && call.args.len() == 1 && call.args.iter().all(is_field)
            }
            Expr::Reference(shared) if shared.mutability.is_none() => is_field(&shared.expr),
            body => is_field(body),
        })
}

/// A variant and the names of its fields, each bound to a variable of its name.
type Case = (String, Vec<String>);

/// Whether `expr` is the name `name` alone.
fn is_path(expr: &Expr, name: &str) -> bool {
    matches!(expr, Expr::Path(of) if of.path.is_ident(name))
}

/// Whether `body` is one `match` whose arms each rebuild, as the type `into`, the variant they
/// match, field by field.
fn keeps_every_case(body: &Block, into: &str) -> bool {
    let Some(Expr::Match(cases)) = only(body) else {
        return false;
    };
    cases.arms.iter().all(|arm| {
        let matched = matched(&arm.pat);
        arm.guard.is_none() && matched.is_some() && matched == built(&arm.body, into)
    })
}

/// The variant `T(E::V { a, b })` matches.
fn matched(pat: &Pat) -> Option<Case> {
    let Pat::TupleStruct(outer) = pat else {
        return None;
    };
    let (Some(inner), 1) = (outer.elems.first(), outer.elems.len()) else {
        return None;
    };
    match inner {
        Pat::Path(unit) => Some((variant(&unit.path)?, Vec::new())),
        Pat::Struct(case) if case.rest.is_none() => {
            let plain = |field: &FieldPat| match (&field.member, &*field.pat) {
                (Member::Named(name), Pat::Ident(bound))
                    if bound.subpat.is_none() && bound.ident == *name =>
                {
                    Some(name.to_string())
                }
                _ => None,
            };
            let fields = case.fields.iter().map(plain).collect::<Option<_>>()?;
            Some((variant(&case.path)?, fields))
        }
        _ => None,
    }
}

/// The variant `into(E::V { a, b })` builds.
fn built(expr: &Expr, into: &str) -> Option<Case> {
    let call = match expr {
        Expr::Block(inner) => return built(only(&inner.block)?, into),
        Expr::Call(call) if call.args.len() == 1 && is_path(&call.func, into) => call,
        _ => return None,
    };
    match call.args.first()? {
        Expr::Path(unit) => Some((variant(&unit.path)?, Vec::new())),
        Expr::Struct(case) if case.rest.is_none() => {
            let plain = |field: &syn::FieldValue| match (&field.member, &field.expr) {
                (Member::Named(name), Expr::Path(bound)) if bound.path.is_ident(name) => {
                    Some(name.to_string())
                }
                _ => None,
            };
            let fields = case.fields.iter().map(plain).collect::<Option<_>>()?;
            Some((variant(&case.path)?, fields))
        }
        _ => None,
    }
}

/// The last name of `path`, which has two.
fn variant(path: &Path) -> Option<String> {
    let last = path.segments.last()?;
    (path.segments.len() == 2).then(|| last.ident.to_string())
}
