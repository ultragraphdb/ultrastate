// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind};
use tla_tools_value::Symbol;

use super::Typer;
use crate::{Field, RecordType, Refusal, SubsetError, TlaType, UnionType, Variant};

impl Typer<'_> {
    /// The type of the union `expr`: tagged record sets make a union type; a record set and a
    /// sentinel record outside it make a record type; anything else is a set of integers, with a
    /// sentinel outside the other parts if one part is a single definition.
    pub(super) fn union_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        name: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        let mut parts = Vec::new();
        flatten(expr, &mut parts);
        let mut variants = Vec::new();
        let mut others = 0_usize;
        for part in &parts {
            match self.tagged_part(ctx, part)? {
                Some(found) => variants.extend(found),
                None => others += 1,
            }
        }
        if !variants.is_empty() {
            if others > 0 {
                let what = format!(
                    "{}, which mixes tagged records with other values",
                    name.unwrap_or("a set")
                );
                return Err(self.refuse(ctx, expr, Refusal::UnsupportedType(what)));
            }
            return tagged_union(name, variants);
        }
        let sentinel = parts
            .iter()
            .find_map(|part| single_definition(part).map(|def| (*part, def)));
        let record = parts.iter().find_map(|part| {
            if let ExprKind::RecordSet(fields) = &part.kind {
                Some((*part, fields))
            } else {
                None
            }
        });
        let what = name.unwrap_or("a set");
        if let Some((record, fields)) = record {
            let Some((part, def)) = sentinel.filter(|_| parts.len() == 2) else {
                let what = format!("{what}, a record set beside other values");
                return Err(self.refuse(ctx, expr, Refusal::UnsupportedType(what)));
            };
            self.record_sentinel(ctx, record, part, def, what)?;
            let sentinel_name = self.model.module().definition_name(def).to_owned();
            return self.record_set_type(ctx, record, fields, name, Some(&sentinel_name));
        }
        let sentinel = match sentinel {
            Some((part, def)) => self.int_sentinel(ctx, &parts, part, def, what)?,
            None => None,
        };
        self.int_type(ctx, expr, name, sentinel)
    }

    /// The variants of `part` if it is a tagged record set or a union-typed definition.
    fn tagged_part(
        &mut self,
        ctx: DefId,
        part: &Expr,
    ) -> Result<Option<Vec<Variant>>, SubsetError> {
        if let ExprKind::RecordSet(fields) = &part.kind
            && fields.iter().any(|(field, _)| field.as_str() == "tag")
            && let TlaType::Union(union) = self.record_set_type(ctx, part, fields, None, None)?
        {
            return Ok(Some(union.variants().to_vec()));
        }
        if let ExprKind::Call { def, args, .. } = &part.kind
            && args.is_empty()
            && !self.model.module().is_standard(*def)
            && let TlaType::Union(union) = self.called_type(ctx, part, *def)?
        {
            return Ok(Some(union.variants().to_vec()));
        }
        Ok(None)
    }

    /// The type of the record set `expr` with `fields`: a union with one variant per tag if it
    /// has a `tag` field, a record type with the sentinel record `sentinel` otherwise.
    pub(super) fn record_set_type(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        fields: &[(Symbol, Expr)],
        name: Option<&str>,
        sentinel: Option<&str>,
    ) -> Result<TlaType, SubsetError> {
        let mut tags = None;
        let mut typed = Vec::new();
        for (field, set) in fields {
            if field.as_str() == "tag" {
                tags = Some(self.tags(ctx, set)?);
                continue;
            }
            let ty = self
                .set_type(ctx, set, None)
                .map_err(|error| field_error(field.as_str(), error))?;
            typed.push(Field::new(field.as_str(), ty, self.at(ctx, set)));
        }
        let Some(tags) = tags else {
            return Ok(TlaType::Record(RecordType::new(name, typed, sentinel)));
        };
        let location = self.at(ctx, expr);
        let variants = tags
            .iter()
            .map(|tag| Variant::new(tag, typed.clone(), location.clone()));
        Ok(TlaType::Union(UnionType::new(name, variants.collect())))
    }

    /// The tags the set `set` of a `tag` field lists.
    fn tags(&self, ctx: DefId, set: &Expr) -> Result<Vec<String>, SubsetError> {
        if let ExprKind::SetEnum(items) = &set.kind
            && let Some(tags) = super::typer_values::string_items(items)
        {
            return Ok(tags);
        }
        let refusal =
            Refusal::UnsupportedType("a tag field that is not a set of strings".to_owned());
        Err(self.refuse(ctx, set, refusal))
    }
}

/// The parts of the union `expr`, through nested `\cup`.
fn flatten<'e>(expr: &'e Expr, parts: &mut Vec<&'e Expr>) {
    if let ExprKind::Builtin {
        op: Builtin::Cup,
        args,
    } = &expr.kind
    {
        for arg in args {
            flatten(arg, parts);
        }
    } else {
        parts.push(expr);
    }
}

/// The definition `{D}` names, for a set of one definition without arguments.
fn single_definition(part: &Expr) -> Option<DefId> {
    let ExprKind::SetEnum(items) = &part.kind else {
        return None;
    };
    let [item] = items.as_slice() else {
        return None;
    };
    let ExprKind::Call { def, args, .. } = &item.kind else {
        return None;
    };
    args.is_empty().then_some(*def)
}

/// `error`, met typing the field `field`: an unbounded domain is refused by the field's name.
fn field_error(field: &str, error: SubsetError) -> SubsetError {
    let Refusal::UnboundedDomain(domain) = error.refusal() else {
        return error;
    };
    let refusal = Refusal::UnboundedField {
        field: field.to_owned(),
        domain: domain.clone(),
    };
    SubsetError::new(refusal, error.location().cloned())
}

/// The union of `variants`, refused if two carry the same tag.
fn tagged_union(name: Option<&str>, variants: Vec<Variant>) -> Result<TlaType, SubsetError> {
    let mut tags = HashSet::new();
    for variant in &variants {
        if !tags.insert(variant.tag().to_owned()) {
            let refusal = Refusal::DuplicateTag(variant.tag().to_owned());
            return Err(SubsetError::new(refusal, Some(variant.location().clone())));
        }
    }
    Ok(TlaType::Union(UnionType::new(name, variants)))
}
