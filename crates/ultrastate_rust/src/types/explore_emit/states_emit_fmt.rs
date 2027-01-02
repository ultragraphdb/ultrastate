// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Value, `Node`, `Message`, and history Gallina formatters for `src/bin/check/states_emit.rs`.

use super::{
    collect_history_only_records, collect_used_types, hist_param_ty, rust_ident, to_i64_expr,
};
use crate::{
    ClusterSchema, CoreDomains, CoreShape, FieldDomain, HistoryElem, ListElemShape, PrintedCluster,
    PrintedDef, PrintedSpec, RustGenError,
};

pub(super) fn emit_value_formatters(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Result<(), RustGenError> {
    let (used_recs, used_enums) = collect_used_types(shape, domains, schema);
    for (ename, vars) in domains.all_enums() {
        if !used_enums.contains(ename) {
            continue;
        }
        let mut arms = Vec::new();
        for v in vars {
            let rv = domains.names().rust_variant(ename, v);
            arms.push(format!("        {crate_name}::{ename}::{rv} => \"{v}\","));
        }
        out.push_str(&format!(
            "fn fmt_e_{}(v: {crate_name}::{ename}) -> &'static str {{\n    match v {{\n{}\n    }}\n}}\n\n",
            rust_ident(ename),
            arms.join("\n")
        ));
    }
    for (rname, fields) in domains.all_records() {
        if rname == "Node" || !used_recs.contains(rname) {
            continue;
        }
        let ctor = match spec.get(rname) {
            Some(PrintedDef::Record(r)) => r.constructor().to_owned(),
            _ => format!("mk{rname}"),
        };
        let mut parts = Vec::with_capacity(fields.len());
        for (f, d) in fields {
            let rf = domains.names().rust_field(rname, f);
            parts.push(fmt_domain_expr(
                crate_name,
                &format!("v.{rf}()"),
                d,
                domains,
                schema,
                rname,
                f,
            )?);
        }
        let ph = vec!["{}"; parts.len()].join(" ");
        out.push_str(&format!(
            "fn fmt_r_{}(v: {crate_name}::{rname}) -> String {{\n    format!(\"({ctor} {ph})\", {})\n}}\n\n",
            rust_ident(rname),
            parts.join(", ")
        ));
    }
    for (rname, ctor, fields) in collect_history_only_records(cluster, domains, schema) {
        let parts: Vec<String> = fields
            .iter()
            .map(|(f, _)| format!("gz(v.{})", rust_ident(f)))
            .collect();
        let ph = vec!["{}"; parts.len()].join(" ");
        out.push_str(&format!(
            "fn fmt_r_{}(v: explore::{rname}) -> String {{\n    format!(\"({ctor} {ph})\", {})\n}}\n\n",
            rust_ident(&rname),
            parts.join(", ")
        ));
    }
    emit_node_fmt(out, crate_name, shape, domains, schema)?;
    emit_msg_fmt(out, crate_name, shape, domains, schema)?;
    emit_hist_fmts(out, domains, schema)?;
    Ok(())
}

fn emit_node_fmt(
    out: &mut String,
    crate_name: &str,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Result<(), RustGenError> {
    let ctor = if schema.node_has_bits() {
        "mkNode'"
    } else {
        shape.node().constructor()
    };
    let fields = domains.record_fields("Node").unwrap_or(&[]);
    let mut parts = Vec::with_capacity(fields.len());
    for (f, d) in fields {
        let rf = domains.names().rust_field("Node", f);
        parts.push(fmt_domain_expr(
            crate_name,
            &format!("v.{rf}()"),
            d,
            domains,
            schema,
            "Node",
            f,
        )?);
    }
    let ph = vec!["{}"; parts.len()].join(" ");
    out.push_str(&format!(
        "fn fmt_node_text(v: {crate_name}::Node) -> String {{\n    format!(\"({ctor} {ph})\", {})\n}}\n\n",
        parts.join(", ")
    ));
    Ok(())
}

fn emit_msg_fmt(
    out: &mut String,
    crate_name: &str,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Result<(), RustGenError> {
    let Some(msg) = shape.message() else {
        return Ok(());
    };
    let msg_vars = domains.all_inductives().get("Message");
    let mut arms = Vec::new();
    for v in msg.variants() {
        let rv = domains.names().rust_variant("Message", v.name());
        let args = msg_vars
            .and_then(|vs| {
                vs.iter()
                    .find(|(n, _)| n == v.name())
                    .map(|(_, a)| a.as_slice())
            })
            .or_else(|| {
                shape
                    .event_map()
                    .get(v.name())
                    .and_then(|ev| domains.event_args(ev))
            })
            .unwrap_or(&[]);
        if args.is_empty() {
            arms.push(format!(
                "        {crate_name}::MessageCase::{rv} => \"{}\".to_owned(),",
                v.name()
            ));
            continue;
        }
        let binds: Vec<String> = args
            .iter()
            .map(|(a, _)| domains.names().rust_variant_arg("Message", v.name(), a))
            .collect();
        let mut parts = Vec::with_capacity(args.len());
        for ((_, d), b) in args.iter().zip(&binds) {
            parts.push(fmt_domain_expr(
                crate_name, b, d, domains, schema, "Message", b,
            )?);
        }
        let ph = vec!["{}"; parts.len()].join(" ");
        arms.push(format!(
            "        {crate_name}::MessageCase::{rv} {{ {} }} => format!(\"({} {ph})\", {}),",
            binds.join(", "),
            v.name(),
            parts.join(", ")
        ));
    }
    out.push_str(&format!(
        "fn fmt_msg_text(v: {crate_name}::Message) -> String {{\n    match v.case() {{\n{}\n    }}\n}}\n\n",
        arms.join("\n")
    ));
    Ok(())
}

fn fmt_domain_expr(
    crate_name: &str,
    expr: &str,
    dom: &FieldDomain,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    owner: &str,
    fname: &str,
) -> Result<String, RustGenError> {
    let out = match dom {
        FieldDomain::IntRange { .. } => format!("gz({})", to_i64_expr(expr, dom, domains)),
        FieldDomain::Bool => format!("gb({expr})"),
        FieldDomain::Enum(e) => format!("fmt_e_{}({expr})", rust_ident(e)),
        FieldDomain::Record(r) | FieldDomain::OptRecord { record: r, .. } => {
            format!("fmt_r_{}({expr})", rust_ident(r))
        }
        FieldDomain::Set { lo, hi } => fmt_set_expr(expr, *lo, *hi, owner, fname)?,
        FieldDomain::Fun { lo, hi, value } => fmt_fun_expr(
            crate_name, expr, *lo, *hi, value, domains, schema, owner, fname,
        )?,
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => fmt_set2d_expr(
            crate_name, expr, *outer_lo, *outer_hi, *inner_lo, *inner_hi, schema, owner, fname,
        )?,
        FieldDomain::Seq { elem, .. } => {
            let inner = fmt_domain_expr(crate_name, "x", elem, domains, schema, owner, fname)?;
            format!(
                "{{ let s = {expr}; let mut acc = \"nil\".to_owned(); for &x in s.as_slice().iter().rev() {{ acc = format!(\"(cons {{}} {{acc}})\", {inner}); }} acc }}"
            )
        }
        FieldDomain::Table { elem, .. } => {
            let inner = fmt_domain_expr(crate_name, "x", elem, domains, schema, owner, fname)?;
            format!(
                "{{ let s = {expr}; let mut acc = \"nil\".to_owned(); for &x in s.iter().rev() {{ acc = format!(\"(cons {{}} {{acc}})\", {inner}); }} acc }}"
            )
        }
        FieldDomain::Inductive(n) => {
            return Err(RustGenError::at(
                format!("{owner}.{fname}"),
                format!("unsupported Inductive `{n}` in explorer state formatter"),
            ));
        }
    };
    Ok(out)
}

fn fmt_set_expr(
    expr: &str,
    lo: i64,
    hi: i64,
    owner: &str,
    fname: &str,
) -> Result<String, RustGenError> {
    if lo < 0 || hi >= 128 {
        return Err(RustGenError::at(
            format!("{owner}.{fname}"),
            format!("Set domain {lo}..={hi} exceeds Text.v Bits range 0..=127"),
        ));
    }
    let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
    Ok(format!(
        "{{ let s = {expr}; let mut mask: u128 = 0; for x in {lo}_i64..={hi}_i64 {{ if s.contains({lo}, {w}, x) {{ mask |= 1_u128 << u32::try_from(x).unwrap_or(0); }} }} format!(\"(st' {{mask}})\") }}"
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "formats bounded Fun domain using crate, bounds, schema list table, and field name"
)]
fn fmt_fun_expr(
    crate_name: &str,
    expr: &str,
    lo: i64,
    hi: i64,
    value: &FieldDomain,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    owner: &str,
    fname: &str,
) -> Result<String, RustGenError> {
    let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(1);
    let vty = match value {
        FieldDomain::IntRange { .. } => "Z".to_owned(),
        FieldDomain::Bool => "bool".to_owned(),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. } => n.clone(),
        FieldDomain::Set { .. } => "Bits".to_owned(),
        FieldDomain::Set2D { .. }
        | FieldDomain::Fun { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. }
        | FieldDomain::Inductive(_) => {
            return Err(RustGenError::at(
                format!("{owner}.{fname}"),
                "unsupported Fun value domain in explorer state formatter",
            ));
        }
    };
    let id = schema.list_types().single_id(&vty).ok_or_else(|| {
        RustGenError::at(
            format!("{owner}.{fname}"),
            format!("missing list helper for `{vty}`"),
        )
    })?;
    let item_fmt = fmt_domain_expr(crate_name, "x", value, domains, schema, owner, fname)?;
    Ok(format!(
        "{{ let arr = {expr}; let d = {{ let x = arr[0]; {item_fmt} }}; let mut rest = \"N{id}'\".to_owned(); for i in (1usize..{len}).rev() {{ let x = arr[i]; rest = format!(\"(C{id}' {{}} {{rest}})\", {item_fmt}); }} format!(\"(f_{owner}_{fname}' {{d}} {{rest}})\") }}"
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "formats bounded Set2D domain using crate, outer/inner bounds, schema list table, and field name"
)]
fn fmt_set2d_expr(
    crate_name: &str,
    expr: &str,
    outer_lo: i64,
    outer_hi: i64,
    inner_lo: i64,
    inner_hi: i64,
    schema: &ClusterSchema,
    owner: &str,
    fname: &str,
) -> Result<String, RustGenError> {
    if inner_lo < 0 || inner_hi >= 128 {
        return Err(RustGenError::at(
            format!("{owner}.{fname}"),
            format!("Set2D inner domain {inner_lo}..={inner_hi} exceeds Text.v Bits range 0..=127"),
        ));
    }
    let olen = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(1);
    let iw = usize::try_from((inner_hi - inner_lo + 1).max(0)).unwrap_or(0);
    let id = schema
        .list_types()
        .single_id("Bits")
        .ok_or_else(|| RustGenError::at(format!("{owner}.{fname}"), "missing Bits list helper"))?;
    Ok(format!(
        "{{ let arr = {expr}; let bits_s = |s: {crate_name}::Set| {{ let mut mask: u128 = 0; for x in {inner_lo}_i64..={inner_hi}_i64 {{ if s.contains({inner_lo}, {iw}, x) {{ mask |= 1_u128 << u32::try_from(x).unwrap_or(0); }} }} format!(\"(st' {{mask}})\") }}; let d = bits_s(arr[0]); let mut rest = \"N{id}'\".to_owned(); for i in (1usize..{olen}).rev() {{ rest = format!(\"(C{id}' {{}} {{rest}})\", bits_s(arr[i])); }} format!(\"(f_{owner}_{fname}' {{d}} {{rest}})\") }}"
    ))
}

fn fmt_hist_leaf(expr: &str, elem: &HistoryElem) -> String {
    match elem {
        HistoryElem::IntRange { .. } => format!("gz({expr})"),
        HistoryElem::Bool => format!("gb({expr})"),
        HistoryElem::Enum(e) => format!("fmt_e_{}({expr})", rust_ident(e)),
        HistoryElem::Record(r) => format!("fmt_r_{}({expr})", rust_ident(r)),
        HistoryElem::Pair(a, b) => format!(
            "format!(\"({{}}, {{}})\", {}, {})",
            fmt_hist_leaf(&format!("{expr}.0"), a),
            fmt_hist_leaf(&format!("{expr}.1"), b)
        ),
        HistoryElem::Triple(a, b, c) => format!(
            "format!(\"(({{}}, {{}}), {{}})\", {}, {}, {})",
            fmt_hist_leaf(&format!("{expr}.0.0"), a),
            fmt_hist_leaf(&format!("{expr}.0.1"), b),
            fmt_hist_leaf(&format!("{expr}.1"), c)
        ),
    }
}

fn emit_hist_fmts(
    out: &mut String,
    _domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Result<(), RustGenError> {
    for (k, hist) in schema.histories().iter().enumerate() {
        let shape = match hist.elem() {
            HistoryElem::IntRange { .. } => ListElemShape::Single("Z".to_owned()),
            HistoryElem::Bool => ListElemShape::Single("bool".to_owned()),
            HistoryElem::Enum(n) | HistoryElem::Record(n) => ListElemShape::Single(n.clone()),
            HistoryElem::Pair(a, b) => ListElemShape::Pair(a.gallina_type(), b.gallina_type()),
            HistoryElem::Triple(a, b, c) => {
                ListElemShape::Triple(a.gallina_type(), b.gallina_type(), c.gallina_type())
            }
        };
        let mut id = schema
            .list_types()
            .get(&shape)
            .ok_or_else(|| RustGenError::at(hist.name(), "missing list helper for history"))?;
        let cons_expr = match hist.elem() {
            HistoryElem::Pair(a, b) => format!(
                "format!(\"(C{id}' {{}} {{}} {{acc}})\", {}, {})",
                fmt_hist_leaf("x.0", a),
                fmt_hist_leaf("x.1", b)
            ),
            HistoryElem::Triple(a, b, c) => format!(
                "format!(\"(C{id}' {{}} {{}} {{}} {{acc}})\", {}, {}, {})",
                fmt_hist_leaf("x.0.0", a),
                fmt_hist_leaf("x.0.1", b),
                fmt_hist_leaf("x.1", c)
            ),
            other @ (HistoryElem::IntRange { .. }
            | HistoryElem::Bool
            | HistoryElem::Enum(_)
            | HistoryElem::Record(_)) => format!(
                "format!(\"(C{id}' {{}} {{acc}})\", {})",
                fmt_hist_leaf("x", other)
            ),
        };
        let mut body = format!(
            "{{ let mut acc = \"N{id}'\".to_owned(); for &x in xs.iter().rev() {{ acc = {cons_expr}; }} acc }}"
        );
        let mut cur_ty = format!("L{id}'");
        let n_idx = hist.indices().len();
        for d in (1..=n_idx).rev() {
            id = schema.list_types().single_id(&cur_ty).ok_or_else(|| {
                RustGenError::at(hist.name(), "missing outer list helper for history")
            })?;
            cur_ty = format!("L{id}'");
            let elem_var = if d == n_idx {
                "xs".to_owned()
            } else {
                format!("ys_{}", d + 1)
            };
            body = format!(
                "{{ let mut acc = \"N{id}'\".to_owned(); for {elem_var} in ys_{d}.iter().rev() {{ let item = {body}; acc = format!(\"(C{id}' {{item}} {{acc}})\"); }} acc }}"
            );
        }
        let arg_name = if n_idx == 0 { "xs" } else { "ys_1" };
        let pty = hist_param_ty(hist);
        out.push_str(&format!(
            "fn fmt_hist_{k}({arg_name}: {pty}) -> String {{\n    {body}\n}}\n\n"
        ));
    }
    Ok(())
}
