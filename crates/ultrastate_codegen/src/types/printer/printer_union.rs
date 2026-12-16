// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use tla_tools_resolve::{DefId, Expr};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, field as field_code, variant};
use crate::utils::names::snake;
use crate::{GenError, RustType, TypeVariant};

impl Printer<'_> {
    /// `code`, a value of the union `from`, where the union `to` is expected, as a value of `to`:
    /// - a local a `match` bound to one variant: the variant of `to` with its tag, built from
    ///   the field bindings;
    /// - a union whose variants all belong to `to`: through `From`;
    /// - a union that holds all variants of `to`: through the function
    ///   [`TypeTable::narrowing_name`] gives, whose fallback T3 leaves unreachable.
    ///
    /// `wider` is each field of the value that may exceed its type, and so of the result.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the matched variant's tag or fields are not one of `to`'s,
    /// or when neither union holds the other's variants.
    pub(super) fn as_union(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &Env,
        (code, from, wider): (String, &str, BTreeMap<String, RustType>),
        to: &str,
    ) -> Result<Printed, GenError> {
        let typed = |built: String| Ok((built, RustType::Union(to.to_owned(), wider)));
        if let Some((union, tag)) = env.variant.get(bare(&code).as_str())
            && union == from
        {
            return match self.matched_as(env, (&bare(&code), from, tag), to) {
                Ok(built) => typed(built),
                Err(why) => Err(self.refuse(
                    ctx,
                    expr,
                    &format!("the {from} tagged {tag:?} where a {to} is expected, {why}"),
                )),
            };
        }
        if self.table.converts(from, to) {
            return typed(format!("{to}::from({})", bare(&code)));
        }
        if self.holds_all(from, to) {
            self.table.use_narrowing(to, from);
            let narrow = self.table.narrowing_name(to, from);
            return typed(format!("{to}::{narrow}({})", bare(&code)));
        }
        Err(self.refuse(
            ctx,
            expr,
            &format!("a {from} where a {to} is expected: neither holds the other's variants"),
        ))
    }

    /// The local `name`, matched as the variant `tag` of `from`, as the variant of `to` with
    /// that tag; or why there is none: `to` lacks the tag, or its fields differ in name or type.
    fn matched_as(
        &self,
        env: &Env,
        (name, from, tag): (&str, &str, &str),
        to: &str,
    ) -> Result<String, &'static str> {
        let lacks = "which has no such variant";
        let (Some(fv), Some(tv)) = (self.variant_of(from, tag), self.variant_of(to, tag)) else {
            return Err(lacks);
        };
        let same = fv.fields().len() == tv.fields().len()
            && fv
                .fields()
                .iter()
                .zip(tv.fields())
                .all(|(f, t)| f.name() == t.name() && f.ty() == t.ty());
        if !same {
            return Err("whose variant of that tag has other fields");
        }
        let mut binds = Vec::new();
        for field in tv.fields() {
            let key = (name.to_owned(), field.name().to_owned());
            let local = env
                .fields
                .get(&key)
                .ok_or("whose fields the match did not bind")?;
            binds.push(field_code(&snake(field.name()), local));
        }
        Ok(variant(to, tag, &binds.join(", ")))
    }

    /// The variant tagged `tag` of the union `union`.
    fn variant_of(&self, union: &str, tag: &str) -> Option<TypeVariant> {
        let variants = self.table.union_variants(union).ok()?;
        variants.iter().find(|v| v.tag() == tag).cloned()
    }

    /// Whether every variant of the union `small` is one of the union `big`'s.
    fn holds_all(&self, big: &str, small: &str) -> bool {
        let (Ok(bvs), Ok(svs)) = (
            self.table.union_variants(big),
            self.table.union_variants(small),
        ) else {
            return false;
        };
        svs.iter().all(|v| bvs.contains(v))
    }
}
