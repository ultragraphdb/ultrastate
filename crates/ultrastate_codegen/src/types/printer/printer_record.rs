// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, ExceptKey, Expr, ExprKind};
use tla_tools_value::Symbol;

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, paren, variant};
use crate::utils::names::{snake, variant_name};
use crate::{GenError, RustType, TypeDef, TypeField, TypeKind};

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
    /// the tag; without, the struct with exactly its fields, defined if none is.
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
        let mut parts = Vec::new();
        for (name, value) in fields {
            let want = declared
                .iter()
                .find(|f| f.name() == name.as_str())
                .map(TypeField::ty)
                .filter(|t| **t != RustType::Unknown)
                .cloned();
            let (c, t) = self.ex(ctx, value, env, want.as_ref())?;
            self.table.refine_field(&strukt, name.as_str(), &t)?;
            parts.push(format!("{}: {}", snake(name.as_str()), t.store(&c)));
        }
        Ok((
            format!("{strukt} {{ {} }}", parts.join(", ")),
            RustType::Struct(strukt),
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
        let mut parts = Vec::new();
        for field in &variant_fields {
            let Some((_, value)) = fields.iter().find(|(n, _)| n.as_str() == field.name()) else {
                return Err(self.refuse(
                    ctx,
                    at,
                    &format!("a {tag} without its field {}", field.name()),
                ));
            };
            let (c, _) = self.ex(ctx, value, env, Some(field.ty()))?;
            parts.push(format!("{}: {}", snake(field.name()), field.ty().store(&c)));
        }
        Ok((
            variant(&union, tag, &parts.join(", ")),
            RustType::Union(union),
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
            RustType::Struct(name) => {
                let ty = self.field_type(self.table.struct_fields(name)?, field)?;
                Ok((ty.load(&format!("{}.{}", paren(&r), snake(field))), ty))
            }
            RustType::Union(union) => {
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
                let ty = self.field_type(fields, field)?;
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
            | RustType::Subset(_)
            | RustType::Unknown => Err(self.refuse(ctx, expr, "a field of other than a record")),
        }
    }

    /// The type of the field `name` among `fields`.
    fn field_type(&self, fields: &[TypeField], name: &str) -> Result<RustType, GenError> {
        fields
            .iter()
            .find(|f| f.name() == name)
            .map(|f| f.ty().clone())
            .ok_or_else(|| GenError::unsupported(format!("the missing field {name}"), None))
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

    /// The type of the part of a value of type `base` that `path` selects.
    pub(crate) fn path_ty(
        &self,
        base: &RustType,
        path: &[ExceptKey],
    ) -> Result<RustType, GenError> {
        let mut ty = base.clone();
        for key in path {
            ty = match (key, &ty) {
                (ExceptKey::Field(f), RustType::Struct(name)) => {
                    self.field_type(self.table.struct_fields(name)?, f.as_str())?
                }
                (
                    ExceptKey::Apply(_),
                    RustType::Array(_, element) | RustType::Seq(_, _, element),
                ) => (**element).clone(),
                (ExceptKey::Field(_) | ExceptKey::Apply(_), other) => {
                    return Err(GenError::unsupported(
                        format!("an EXCEPT path into {other:?}"),
                        None,
                    ));
                }
            };
        }
        Ok(ty)
    }
}
