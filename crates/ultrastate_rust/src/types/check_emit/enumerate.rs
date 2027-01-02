// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Domain enumeration expressions, `cover2` differing fillings, and Gallina value formatters
//! emitted into `src/bin/check.rs`.

use super::super::rust_emit::absent::eval_record_const_fields;
use crate::{
    to_snake_case, CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError,
};

pub(super) fn enumerate_domain_expr(
    crate_name: &str,
    dom: &FieldDomain,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let mut vals: Vec<i64> = Vec::new();
            if let Some(c) = extra {
                if *c < *lo || *c > *hi {
                    vals.push(*c);
                }
            }
            vals.extend(*lo..=*hi);
            let parts: Vec<String> = vals
                .iter()
                .map(|v| format!("{v}_{}", domains.int_width().as_rust()))
                .collect();
            Ok(format!("[{}]", parts.join(", ")))
        }
        FieldDomain::Bool => Ok("[false, true]".to_owned()),
        FieldDomain::Enum(name) => {
            let vars = domains
                .all_enums()
                .get(name)
                .ok_or_else(|| RustGenError::at(name, "missing enum"))?;
            let parts: Vec<String> = vars
                .iter()
                .map(|v| {
                    format!(
                        "{crate_name}::{name}::{}",
                        domains.names().rust_variant(name, v)
                    )
                })
                .collect();
            Ok(format!("[{}]", parts.join(", ")))
        }
        FieldDomain::Set { lo, hi } => Ok(enum_set_expr(crate_name, *lo, *hi)),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            let len = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
            let inner = enum_set_expr(crate_name, *inner_lo, *inner_hi);
            Ok(enum_array_expr(len, &inner))
        }
        FieldDomain::Fun { lo, hi, value }
        | FieldDomain::Table {
            lo,
            hi,
            elem: value,
        } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            let inner = enumerate_domain_expr(crate_name, value, spec, domains)?;
            Ok(enum_array_expr(len, &inner))
        }
        FieldDomain::Seq { max_len, elem } => {
            let inner = enumerate_domain_expr(crate_name, elem, spec, domains)?;
            let elem_ty = super::super::rust_emit::rust_type_for(elem, domains);
            let name = super::super::rust_emit::seq_struct_name(*max_len, &elem_ty);
            Ok(format!(
                "{{ let base = {inner}; let mut out = vec![{crate_name}::{name}::EMPTY]; let mut cur = vec![vec![]]; for _ in 0..{max_len} {{ let mut next = Vec::new(); for row in &cur {{ for &v in &base {{ let mut r = row.clone(); r.push(v); if let Some(s) = {crate_name}::{name}::try_from_slice(&r) {{ out.push(s); }} next.push(r); }} }} cur = next; }} out }}"
            ))
        }
        FieldDomain::Record(name) | FieldDomain::OptRecord { record: name, .. } => {
            enum_record_expr(crate_name, name, spec, domains)
        }
        FieldDomain::Inductive(name) => enum_inductive_expr(crate_name, name, spec, domains),
    }
}

fn enum_set_expr(crate_name: &str, lo: i64, hi: i64) -> String {
    let w = u32::try_from((hi - lo + 1).max(0)).unwrap_or(0);
    let max_bits = 1u64 << w;
    // Matches `Cover.v`'s `tables w [false; true]`: bit 0 (index `lo`) varies slowest.
    format!(
        "(0_u64..{max_bits}).filter_map(|k| {{ let mut b = 0_u64; for i in 0_u32..{w} {{ if (k & (1_u64 << ({w} - 1 - i))) != 0 {{ b |= 1_u64 << i; }} }} {crate_name}::SetBits::try_from(b).ok().and_then(|raw| {crate_name}::Set::try_new(raw, {w})) }}).collect::<Vec<_>>()"
    )
}

fn enum_array_expr(len: usize, inner: &str) -> String {
    format!(
        "{{ let base = {inner}; let mut acc = vec![vec![]]; for _ in 0..{len} {{ let mut next = Vec::new(); for row in &acc {{ for &v in &base {{ let mut r = row.clone(); r.push(v); next.push(r); }} }} acc = next; }} acc.into_iter().map(|r| {{ let mut arr = [base[0]; {len}]; arr.copy_from_slice(&r); arr }}).collect::<Vec<_>>() }}"
    )
}

pub(super) fn opt_record_flag_and_const<'a>(
    domains: &'a CoreDomains,
    name: &str,
) -> Option<(&'a str, &'a str)> {
    match domains.opt_record(name)? {
        FieldDomain::OptRecord {
            flag, absent_const, ..
        } => Some((flag.as_str(), absent_const.as_str())),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::Fun { .. }
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => None,
    }
}

fn enum_record_expr(
    crate_name: &str,
    name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let fields = domains
        .record_fields(name)
        .ok_or_else(|| RustGenError::at(name, "missing record"))?;
    let opt = opt_record_flag_and_const(domains, name);
    let mut body = String::from("{ let mut out = Vec::new(); ");
    if let Some((flag, absent_const)) = opt {
        let vals = eval_record_const_fields(spec, domains, name, absent_const)?;
        let prefix = format!("{crate_name}::");
        let mut absent_args = Vec::with_capacity(fields.len());
        for (f, _) in fields {
            let v = vals.get(f).ok_or_else(|| {
                RustGenError::at(name, format!("absent constant missing field `{f}`"))
            })?;
            absent_args.push(v.to_rust_expr(domains, &prefix)?);
        }
        body.push_str(&format!(
            "if let Some(rec) = {crate_name}::{name}::try_new({}) {{ out.push(rec); }} ",
            absent_args.join(", ")
        ));
        for (f, fd) in fields {
            if f == flag {
                continue;
            }
            let rf = domains.names().rust_field(name, f);
            let fvals = enumerate_domain_expr(crate_name, fd, spec, domains)?;
            body.push_str(&format!("for f_{rf} in {fvals} {{ "));
        }
        let args: Vec<String> = fields
            .iter()
            .map(|(f, _)| {
                if f == flag {
                    "true".to_owned()
                } else {
                    format!("f_{}", domains.names().rust_field(name, f))
                }
            })
            .collect();
        body.push_str(&format!(
            "if let Some(rec) = {crate_name}::{name}::try_new({}) {{ out.push(rec); }} ",
            args.join(", ")
        ));
        for (f, _) in fields {
            if f != flag {
                body.push_str("} ");
            }
        }
        body.push_str("out }");
        return Ok(body);
    }
    for (f, fd) in fields {
        let rf = domains.names().rust_field(name, f);
        let vals = enumerate_domain_expr(crate_name, fd, spec, domains)?;
        body.push_str(&format!("for f_{rf} in {vals} {{ "));
    }
    let args: Vec<String> = fields
        .iter()
        .map(|(f, _)| format!("f_{}", domains.names().rust_field(name, f)))
        .collect();
    body.push_str(&format!(
        "if let Some(rec) = {crate_name}::{name}::try_new({}) {{ out.push(rec); }} ",
        args.join(", ")
    ));
    for _ in fields {
        body.push_str("} ");
    }
    body.push_str("out }");
    Ok(body)
}

fn enum_inductive_expr(
    crate_name: &str,
    name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let vars = domains
        .all_inductives()
        .get(name)
        .ok_or_else(|| RustGenError::at(name, "missing inductive"))?;
    let mut body = String::from("{ let mut out = Vec::new(); ");
    for (vname, args) in vars {
        let ctor = to_snake_case(vname);
        if args.is_empty() {
            body.push_str(&format!("out.push({crate_name}::{name}::{ctor}()); "));
            continue;
        }
        for (a, ad) in args {
            let ra = domains.names().rust_variant_arg(name, vname, a);
            let vals = enumerate_domain_expr(crate_name, ad, spec, domains)?;
            body.push_str(&format!("for a_{ra} in {vals} {{ "));
        }
        let call_args: Vec<String> = args
            .iter()
            .map(|(a, _)| format!("a_{}", domains.names().rust_variant_arg(name, vname, a)))
            .collect();
        body.push_str(&format!(
            "if let Some(v) = {crate_name}::{name}::{ctor}({}) {{ out.push(v); }} ",
            call_args.join(", ")
        ));
        for _ in args {
            body.push_str("} ");
        }
    }
    body.push_str("out }");
    Ok(body)
}

pub(super) fn fmt_set_list_expr(expr: &str, lo: i64, hi: i64) -> String {
    let w = u64::try_from((hi - lo + 1).max(0)).unwrap_or(0);
    format!(
        "{{ let bits = {expr}.bits(); let items: Vec<String> = (0_u64..{w}).filter(|i| (u64::from(bits) & (1_u64 << i)) != 0).map(|i| gz({lo} + i64::try_from(i).unwrap_or(0))).collect(); format!(\"[{{}}]\", items.join(\"; \")) }}"
    )
}

pub(super) fn fmt_event_arg_expr(expr: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Set { lo, hi } => {
            format!(
                "format!(\"(mem {{}})\", {})",
                fmt_set_list_expr(expr, *lo, *hi)
            )
        }
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Fun { .. }
        | FieldDomain::Set2D { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => fmt_value_expr(expr, dom),
    }
}

pub(super) fn fmt_value_expr(expr: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => format!("gz(i64::from({expr}))"),
        FieldDomain::Bool => format!("gb({expr})"),
        FieldDomain::Enum(name) => format!("fmt_{}({expr})", to_snake_case(name)),
        FieldDomain::Record(name) | FieldDomain::OptRecord { record: name, .. } => {
            format!("fmt_{}({expr})", to_snake_case(name))
        }
        FieldDomain::Inductive(name) => format!("fmt_{}({expr})", to_snake_case(name)),
        FieldDomain::Set { lo, hi } => {
            let w = u64::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            format!(
                "{{ let bits = ({expr}).bits(); let terms: Vec<String> = (0_u64..{w}).filter(|i| (u64::from(bits) & (1_u64 << i)) != 0).map(|i| format!(\"(x =? {{}})\", gz(({lo}) + i64::try_from(i).unwrap_or(0)))).collect(); if terms.is_empty() {{ \"(fun _ => false)\".to_owned() }} else {{ format!(\"(fun x => {{}})\", terms.join(\" || \")) }} }}"
            )
        }
        FieldDomain::Fun { lo, hi: _, value } => {
            let elem = fmt_value_expr("*item", value);
            format!(
                "{{ let arr = {expr}; let mut s = String::from(\"(fun x => \"); for (idx, item) in arr.iter().enumerate() {{ let k = gz(({lo}) + i64::try_from(idx).unwrap_or(0)); if idx + 1 == arr.len() {{ s.push_str(&{{ {elem} }}); }} else {{ s.push_str(&format!(\"if x =? {{k}} then {{}} else \", {elem})); }} }} s.push(')'); s }}"
            )
        }
        FieldDomain::Seq { elem, .. } => {
            let efmt = fmt_value_expr("*item", elem);
            format!("format!(\"[{{}}]\", ({expr}).as_slice().iter().map(|item| {efmt}).collect::<Vec<_>>().join(\"; \"))")
        }
        FieldDomain::Table { elem, .. } => {
            let efmt = fmt_value_expr("*item", elem);
            format!("format!(\"[{{}}]\", ({expr}).iter().map(|item| {efmt}).collect::<Vec<_>>().join(\"; \"))")
        }
        FieldDomain::Set2D {
            outer_lo,
            outer_hi: _,
            inner_lo,
            inner_hi,
        } => {
            let iw = u64::try_from((inner_hi - inner_lo + 1).max(0)).unwrap_or(0);
            format!(
                "{{ let arr = {expr}; let mut s = String::from(\"(fun x y => \"); for (idx, item) in arr.iter().enumerate() {{ let k = gz(({outer_lo}) + i64::try_from(idx).unwrap_or(0)); let bits = item.bits(); let terms: Vec<String> = (0_u64..{iw}).filter(|j| (u64::from(bits) & (1_u64 << j)) != 0).map(|j| format!(\"(y =? {{}})\", gz(({inner_lo}) + i64::try_from(j).unwrap_or(0)))).collect(); let row = if terms.is_empty() {{ \"false\".to_owned() }} else {{ format!(\"({{}})\", terms.join(\" || \")) }}; if idx + 1 == arr.len() {{ s.push_str(&row); }} else {{ s.push_str(&format!(\"if x =? {{k}} then {{row}} else \")); }} }} s.push(')'); s }}"
            )
        }
    }
}

pub(super) fn find_record_ctor(spec: &PrintedSpec, shape: &CoreShape, name: &str) -> String {
    if name == "Node" {
        return shape.node().constructor().to_owned();
    }
    if let Some(PrintedDef::Record(rec)) = spec.get(name) {
        return rec.constructor().to_owned();
    }
    format!("mk{name}")
}

pub(super) fn format_instance_expr(shape: &CoreShape, domains: &CoreDomains) -> String {
    let mut parts = vec![shape.constants().constructor().to_owned()];
    for field in shape.constants().fields() {
        if let Some(v) = domains.const_ints().get(field.name()) {
            parts.push(if *v < 0 {
                format!("({v})")
            } else {
                v.to_string()
            });
        } else if let Some(b) = domains.const_bools().get(field.name()) {
            parts.push(if *b { "true" } else { "false" }.to_owned());
        }
    }
    parts.join(" ")
}
