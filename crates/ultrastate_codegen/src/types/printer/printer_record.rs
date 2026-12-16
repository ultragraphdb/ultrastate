// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use tla_tools_resolve::{DefId, Expr, ExprKind};
use tla_tools_value::Symbol;

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, field as field_code, paren, variant};
use crate::utils::names::{snake, variant_name};
use crate::{GenError, IntRange, RustType, TypeDef, TypeField, TypeKind};

impl Printer<'_> {
    /// A string literal as a variant of the enum `want`.
    pub(crate) fn str_lit(
        &self,
        ctx: DefId,
        expr: &Expr,
        text: &str,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        if let Some(RustType::Enum(name)) = want {
            return Ok((
                format!("{name}::{}", variant_name(text)),
                RustType::Enum(name.clone()),
            ));
        }
        Err(self.refuse(
            ctx,
            expr,
            &format!("the string {text:?} where no enumeration is expected"),
        ))
    }

    /// A record literal: with a `tag`, a variant of the union with the fewest variants that has
    /// the tag; without, the struct with exactly its fields, defined if none is. The type names
    /// the fields whose value may lie outside their declared type, and every field of a struct no
    /// definition names, which declares none.
    pub(crate) fn record(
        &mut self,
        ctx: DefId,
        fields: &[(Symbol, Expr)],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        if let Some((_, tag)) = fields.iter().find(|(n, _)| n.as_str() == "tag") {
            let ExprKind::Str(tag_text) = &tag.kind else {
                return Err(self.refuse(ctx, tag, "a tag that is not a string literal"));
            };
            return self.variant_literal(ctx, tag, tag_text.as_str(), fields, env);
        }
        let Some((_, first)) = fields.first() else {
            return Err(GenError::Internal("a record without fields".to_owned()));
        };
        let names: Vec<String> = fields.iter().map(|(n, _)| n.as_str().to_owned()).collect();
        let within = self.spec().def(ctx).name.as_str().to_owned();
        let strukt = self.table.struct_for(&names, &self.at(ctx, first), &within);
        let declared = self.table.struct_fields(&strukt)?.to_vec();
        let built = self.table.is_built_in(&strukt);
        let (mut parts, mut wider) = (Vec::new(), BTreeMap::new());
        for (name, value) in fields {
            let want = declared
                .iter()
                .find(|f| f.name() == name.as_str())
                .map(TypeField::ty)
                .filter(|t| **t != RustType::Unknown)
                .cloned();
            let (c, t) = self.ex(ctx, value, env, want.as_ref())?;
            let held = match &want {
                Some(own) => own.merge(&t)?,
                None => t.clone(),
            };
            if built {
                (self.table).refine_field(&strukt, name.as_str(), &t.declared())?;
            }
            if built || want.is_some_and(|own| own != held) {
                let _new = wider.insert(name.as_str().to_owned(), held);
            }
            parts.push(field_code(&snake(name.as_str()), &t.store(&c)));
        }
        Ok((
            format!("{strukt} {{ {} }}", parts.join(", ")),
            RustType::Struct(strukt, wider),
        ))
    }

    /// The record literal `fields` tagged `tag` as a variant.
    fn variant_literal(
        &mut self,
        ctx: DefId,
        at: &Expr,
        tag: &str,
        fields: &[(Symbol, Expr)],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let mut best: Option<(&TypeDef, &[TypeField], usize)> = None;
        for def in self.table.defs() {
            if let TypeKind::Union(variants) = def.kind()
                && let Some(v) = variants.iter().find(|v| v.tag() == tag)
                && best.is_none_or(|(_, _, size)| variants.len() < size)
            {
                best = Some((def, v.fields(), variants.len()));
            }
        }
        let Some((def, variant_fields, _)) = best else {
            return Err(self.refuse(ctx, at, &format!("the tag {tag:?}, which no union has")));
        };
        let union = def.name().to_owned();
        let variant_fields = variant_fields.to_vec();
        let (mut parts, mut wider) = (Vec::new(), BTreeMap::new());
        for field in &variant_fields {
            let Some((_, value)) = fields.iter().find(|(n, _)| n.as_str() == field.name()) else {
                return Err(self.refuse(
                    ctx,
                    at,
                    &format!("a {tag} without its field {}", field.name()),
                ));
            };
            let (c, ty) = self.ex(ctx, value, env, Some(field.ty()))?;
            if !self.table.field_holds(&union, tag, field, &ty)? {
                let key = format!("{tag}.{}", field.name());
                let _new = wider.insert(key, field.ty().merge(&ty)?);
            }
            parts.push(field_code(&snake(field.name()), &field.ty().store(&c)));
        }
        Ok((
            variant(&union, tag, &parts.join(", ")),
            RustType::Union(union, wider),
        ))
    }

    /// `r.f`: a struct's field, or the binding of a union variant's field that a `match` made.
    pub(crate) fn dot(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Dot { record, field } = &expr.kind else {
            return Err(GenError::Internal("a field access expected".to_owned()));
        };
        let field = field.as_str();
        let (r, rt) = self.ex(ctx, record, env, None)?;
        match &rt {
            RustType::Struct(name, wider) => {
                let ty = match wider.get(field) {
                    Some(ty) => ty.clone(),
                    None => self.field_type(self.table.struct_fields(name)?, field)?,
                };
                Ok((ty.load(&format!("{}.{}", paren(&r), snake(field))), ty))
            }
            RustType::Union(union, wider) => {
                let Some((matched, tag)) = env.variant.get(&r).cloned() else {
                    return Err(self.refuse(
                        ctx,
                        expr,
                        &format!("{r}.{field} outside a CASE on its tag"),
                    ));
                };
                let variants = self.table.union_variants(union)?;
                let fields = variants
                    .iter()
                    .find(|v| v.tag() == tag && matched == *union)
                    .map(|v| v.fields())
                    .ok_or_else(|| GenError::Internal(format!("no variant {tag} of {union}")))?;
                let ty = match wider.get(&format!("{tag}.{field}")) {
                    Some(ty) => ty.clone(),
                    None => self.field_type(fields, field)?,
                };
                let local = env
                    .fields
                    .get(&(r.clone(), field.to_owned()))
                    .ok_or_else(|| GenError::Internal(format!("no local for {r}.{field}")))?;
                Ok((ty.load(local), ty))
            }
            RustType::Int(_)
            | RustType::Bool
            | RustType::Enum(_)
            | RustType::Bits(_)
            | RustType::Array(..)
            | RustType::Opt(_)
            | RustType::Seq(..)
            | RustType::Subset(..)
            | RustType::Unknown => Err(self.refuse(ctx, expr, "a field of other than a record")),
        }
    }

    /// `f[x]`: a function's value, read through `at`, or a sequence's item.
    pub(crate) fn func_app(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::FuncApp { func, args } = &expr.kind else {
            return Err(GenError::Internal(
                "a function application expected".to_owned(),
            ));
        };
        if let ExprKind::Local(local) = &func.kind
            && let Some((name, ranges)) = env.tuple(local)
        {
            return tuple_item(name, ranges, args).ok_or_else(|| {
                self.refuse(
                    ctx,
                    expr,
                    "an item of a tuple other than x[i], i in its length",
                )
            });
        }
        let (f, ft) = self.ex(ctx, func, env, None)?;
        if let RustType::Seq(name, _, element) = ft {
            return self.seq_app(ctx, expr, (&f, &name, *element), args, env);
        }
        let RustType::Array(_, element) = ft else {
            return Err(self.refuse(ctx, expr, "an application of other than a function"));
        };
        let [arg] = args.as_slice() else {
            return Err(self.refuse(ctx, expr, "a function applied to more than one argument"));
        };
        let (a, _) = self.ex(ctx, arg, env, None)?;
        Ok((
            element.load(&format!("at(&{}, {})", paren(&f), bare(&a))),
            *element,
        ))
    }
}

/// The item `x[i]` of the tuple `name` whose items lie in `ranges`, `args` being a literal `i`
/// in `1..=ranges.len()`; `None` for any other arguments.
fn tuple_item(name: &str, ranges: &[IntRange], args: &[Expr]) -> Option<Printed> {
    let [
        Expr {
            kind: ExprKind::Int(i),
            ..
        },
    ] = args
    else {
        return None;
    };
    let at = usize::try_from(*i).ok()?.checked_sub(1)?;
    let range = ranges.get(at)?;
    Some((format!("{name}.{at}"), RustType::Int(*range)))
}
