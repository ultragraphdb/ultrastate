// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Computes narrowest integer/set widths and infers the `InitNode` parameter domain.

use std::collections::BTreeMap;

use super::{FieldDomain, IntWidth, NamedFields, SetWidth, VariantDomains};
use crate::{AstTerm, CoreShape, RustGenError};

pub(super) fn compute_widths(
    records: &BTreeMap<String, NamedFields>,
    inductives: &BTreeMap<String, VariantDomains>,
    events: &BTreeMap<String, NamedFields>,
) -> Result<(IntWidth, Option<SetWidth>), RustGenError> {
    let mut min_i: i64 = 0;
    let mut max_i: i64 = 0;
    let mut max_set: u64 = 0;
    let mut has_set = false;
    let mut visit =
        |dom: &FieldDomain| collect_bounds(dom, &mut min_i, &mut max_i, &mut max_set, &mut has_set);
    for fields in records.values() {
        for (name, dom) in fields {
            if name != "__opt_record__" {
                visit(dom)?;
            }
        }
    }
    for variants in inductives.values() {
        for (_, args) in variants {
            for (_, dom) in args {
                visit(dom)?;
            }
        }
    }
    for args in events.values() {
        for (_, dom) in args {
            visit(dom)?;
        }
    }
    let int_width = select_int_width(min_i, max_i)?;
    let set_width = select_set_width(has_set, max_set)?;
    Ok((int_width, set_width))
}

fn select_int_width(min_i: i64, max_i: i64) -> Result<IntWidth, RustGenError> {
    if min_i >= i64::from(i8::MIN) && max_i <= i64::from(i8::MAX) {
        Ok(IntWidth::I8)
    } else if min_i >= i64::from(i16::MIN) && max_i <= i64::from(i16::MAX) {
        Ok(IntWidth::I16)
    } else if min_i >= i64::from(i32::MIN) && max_i <= i64::from(i32::MAX) {
        Ok(IntWidth::I32)
    } else {
        Err(RustGenError::new(format!(
            "domain range {min_i}..={max_i} is past i32"
        )))
    }
}

fn select_set_width(has_set: bool, max_set: u64) -> Result<Option<SetWidth>, RustGenError> {
    if !has_set {
        Ok(None)
    } else if max_set <= 8 {
        Ok(Some(SetWidth::U8))
    } else if max_set <= 16 {
        Ok(Some(SetWidth::U16))
    } else if max_set <= 32 {
        Ok(Some(SetWidth::U32))
    } else if max_set <= 64 {
        Ok(Some(SetWidth::U64))
    } else {
        Err(RustGenError::new(format!(
            "Set width {max_set} exceeds 64 members"
        )))
    }
}

fn collect_bounds(
    dom: &FieldDomain,
    min_i: &mut i64,
    max_i: &mut i64,
    max_set: &mut u64,
    has_set: &mut bool,
) -> Result<(), RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            *min_i = (*min_i).min(*lo);
            *max_i = (*max_i).max(*hi);
            if let Some(c) = extra {
                *min_i = (*min_i).min(*c);
                *max_i = (*max_i).max(*c);
            }
        }
        FieldDomain::Set { lo, hi } => {
            if hi < lo {
                return Err(RustGenError::new(format!(
                    "Set range {lo}..={hi} is inverted"
                )));
            }
            let width = hi - lo + 1;
            if width > 64 {
                return Err(RustGenError::new(format!(
                    "Set range {lo}..={hi} has width {width}, which exceeds 64"
                )));
            }
            *has_set = true;
            *max_set = (*max_set).max(u64::try_from(width).unwrap_or(65));
        }
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            if outer_hi < outer_lo || inner_hi < inner_lo {
                return Err(RustGenError::new(format!(
                    "Set2D range ({outer_lo}..={outer_hi}) -> ({inner_lo}..={inner_hi}) is inverted"
                )));
            }
            let inner_w = inner_hi - inner_lo + 1;
            if inner_w > 64 {
                return Err(RustGenError::new(format!(
                    "Set2D inner range {inner_lo}..={inner_hi} has width {inner_w}, which exceeds 64"
                )));
            }
            *has_set = true;
            *max_set = (*max_set).max(u64::try_from(inner_w).unwrap_or(65));
        }
        FieldDomain::Fun { lo, hi, value } => {
            *min_i = (*min_i).min(*lo);
            *max_i = (*max_i).max(*hi);
            collect_bounds(value, min_i, max_i, max_set, has_set)?;
        }
        FieldDomain::Seq { elem, .. } => {
            collect_bounds(elem, min_i, max_i, max_set, has_set)?;
        }
        FieldDomain::Table { lo, hi, elem } => {
            *min_i = (*min_i).min(*lo);
            *max_i = (*max_i).max(*hi);
            collect_bounds(elem, min_i, max_i, max_set, has_set)?;
        }
        FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::OptRecord { .. } => {}
    }
    Ok(())
}

pub(super) fn infer_init_param_domain(
    shape: &CoreShape,
    records: &BTreeMap<String, NamedFields>,
) -> Result<Option<FieldDomain>, RustGenError> {
    let Some(param) = shape.init_param() else {
        return Ok(None);
    };
    let mut body = shape.init_body();
    while let AstTerm::Let { body: rest, .. } = body {
        body = rest;
    }
    let AstTerm::App { head, args, .. } = body else {
        return Err(RustGenError::at(
            "InitNode",
            "cannot infer parameter domain from `InitNode` body",
        ));
    };
    let want_ctor = format!("Proof.Spec.{}", shape.node().constructor());
    if !matches!(head.as_ref(), AstTerm::Ident(name) if name == &want_ctor) {
        return Err(RustGenError::at(
            "InitNode",
            format!("`InitNode` must construct `{}`", shape.node().constructor()),
        ));
    }
    let node_doms = records
        .get("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing `Node` domains"))?;
    for (field, arg) in shape.node().fields().iter().zip(args) {
        if matches!(arg.term(), AstTerm::Ident(n) if n == param.name()) {
            if let Some((_, dom)) = node_doms.iter().find(|(k, _)| k == field.name()) {
                return Ok(Some(dom.clone()));
            }
        }
    }
    Err(RustGenError::at(
        "InitNode",
        format!(
            "cannot infer domain for parameter `{}` from `Node` fields",
            param.name()
        ),
    ))
}
