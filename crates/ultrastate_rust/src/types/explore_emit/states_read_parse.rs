// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Value, `Node`, `Message`, and history S-expression parsers for `src/bin/check/states_read.rs`.

use super::{
    collect_history_only_records, collect_used_types, hist_rust_ty, int_rust_ty, rust_ident,
    set_bits_rust_ty,
};
use crate::{
    ClusterSchema, CoreDomains, CoreShape, FieldDomain, HistoryElem, PrintedCluster, PrintedSpec,
};

pub(super) fn emit_value_parsers(
    out: &mut String,
    crate_name: &str,
    _spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) {
    let (used_recs, used_enums) = collect_used_types(shape, domains, schema);
    for (ename, vars) in domains.all_enums() {
        if !used_enums.contains(ename) {
            continue;
        }
        let mut arms = Vec::new();
        for v in vars {
            let rv = domains.names().rust_variant(ename, v);
            arms.push(format!(
                "        Sexpr::Atom(a) if a == \"{v}\" => Ok({crate_name}::{ename}::{rv}),"
            ));
        }
        out.push_str(&format!(
            "fn parse_e_{}(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<{crate_name}::{ename}, String> {{\n    match resolve(defs, expr) {{\n{}\n        other @ (Sexpr::Atom(_) | Sexpr::List(_)) => Err(format!(\"bad {ename}: {{other:?}}\")),\n    }}\n}}\n\n",
            rust_ident(ename),
            arms.join("\n")
        ));
    }
    for (rname, fields) in domains.all_records() {
        if rname == "Node" || !used_recs.contains(rname) {
            continue;
        }
        let mut args = Vec::new();
        let mut parse_lines = Vec::new();
        for (i, (f, d)) in fields.iter().enumerate() {
            let rf = domains.names().rust_field(rname, f);
            let pe =
                parse_domain_expr(crate_name, &format!("&xs[{}]", i + 1), d, domains, false, 0);
            parse_lines.push(format!("    let {rf} = {pe};"));
            args.push(rf);
        }
        out.push_str(&format!(
            "fn parse_r_{}(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<{crate_name}::{rname}, String> {{\n\
                 let Sexpr::List(xs) = resolve(defs, expr) else {{ return Err(\"expected {rname}\".to_owned()); }};\n\
                 if xs.len() != {} {{ return Err(\"bad {rname} arity\".to_owned()); }}\n{}\n\
                 {crate_name}::{rname}::try_new({}).ok_or_else(|| \"{rname} domain check failed\".to_owned())\n}}\n\n",
            rust_ident(rname),
            fields.len() + 1,
            parse_lines.join("\n"),
            args.join(", ")
        ));
    }
    for (rname, _ctor, fields) in collect_history_only_records(cluster, domains, schema) {
        let mut args = Vec::new();
        let mut lines = Vec::new();
        for (i, (f, _)) in fields.iter().enumerate() {
            let rf = rust_ident(f);
            lines.push(format!("    let {rf} = parse_z(defs, &xs[{}])?;", i + 1));
            args.push(rf);
        }
        out.push_str(&format!(
            "fn parse_r_{}(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<explore::{rname}, String> {{\n\
                 let Sexpr::List(xs) = resolve(defs, expr) else {{ return Err(\"expected {rname}\".to_owned()); }};\n\
                 if xs.len() != {} {{ return Err(\"bad {rname} arity\".to_owned()); }}\n{}\n\
                 explore::{rname}::try_new({}).ok_or_else(|| \"{rname} domain check failed\".to_owned())\n}}\n\n",
            rust_ident(&rname),
            fields.len() + 1,
            lines.join("\n"),
            args.join(", ")
        ));
    }
    emit_node_parser(out, crate_name, domains, schema);
    emit_msg_parser(out, crate_name, shape, domains);
    emit_hist_parsers(out, schema);
}

fn emit_node_parser(
    out: &mut String,
    crate_name: &str,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) {
    let fields = domains.record_fields("Node").unwrap_or(&[]);
    let mut lines = Vec::new();
    let mut args = Vec::new();
    for (i, (f, d)) in fields.iter().enumerate() {
        let rf = domains.names().rust_field("Node", f);
        let pe = parse_domain_expr(
            crate_name,
            &format!("&xs[{}]", i + 1),
            d,
            domains,
            schema.node_has_bits(),
            0,
        );
        lines.push(format!("    let {rf} = {pe};"));
        args.push(rf);
    }
    out.push_str(&format!(
        "fn parse_node(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<{crate_name}::Node, String> {{\n\
             let Sexpr::List(xs) = resolve(defs, expr) else {{ return Err(\"expected Node\".to_owned()); }};\n\
             if xs.len() != {} {{ return Err(\"bad Node arity\".to_owned()); }}\n{}\n\
             {crate_name}::Node::try_new({}).ok_or_else(|| \"Node domain check failed\".to_owned())\n}}\n\n",
        fields.len() + 1,
        lines.join("\n"),
        args.join(", ")
    ));
}

fn emit_msg_parser(out: &mut String, crate_name: &str, shape: &CoreShape, domains: &CoreDomains) {
    let Some(msg) = shape.message() else {
        return;
    };
    let msg_vars = domains.all_inductives().get("Message");
    let mut arms = Vec::new();
    for v in msg.variants() {
        let ctor_fn = crate::to_snake_case(v.name());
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
                "        Sexpr::Atom(a) if a == \"{}\" => Ok({crate_name}::Message::{ctor_fn}()),",
                v.name()
            ));
            continue;
        }
        let parsed: Vec<String> = args
            .iter()
            .enumerate()
            .map(|(i, (_, d))| {
                parse_domain_expr(crate_name, &format!("&xs[{}]", i + 1), d, domains, false, 0)
            })
            .collect();
        arms.push(format!(
            "        Sexpr::List(xs) if xs.len() == {} && matches!(&xs[0], Sexpr::Atom(t) if t == \"{}\") => {crate_name}::Message::{ctor_fn}({}).ok_or_else(|| \"Message {} domain check failed\".to_owned()),",
            args.len() + 1,
            v.name(),
            parsed.join(", "),
            v.name()
        ));
    }
    out.push_str(&format!(
        "fn parse_msg(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<{crate_name}::Message, String> {{\n    match resolve(defs, expr) {{\n{}\n        other @ (Sexpr::Atom(_) | Sexpr::List(_)) => Err(format!(\"bad Message: {{other:?}}\")),\n    }}\n}}\n\n",
        arms.join("\n")
    ));
}

fn parse_domain_expr(
    crate_name: &str,
    arg: &str,
    dom: &FieldDomain,
    domains: &CoreDomains,
    bits: bool,
    depth: usize,
) -> String {
    match dom {
        FieldDomain::IntRange { .. } => {
            let rty = int_rust_ty(domains);
            if rty == "i64" {
                format!("parse_z(defs, {arg})?")
            } else {
                format!("{rty}::try_from(parse_z(defs, {arg})?).map_err(|_| \"int out of range\".to_owned())?")
            }
        }
        FieldDomain::Bool => format!("parse_b(defs, {arg})?"),
        FieldDomain::Enum(e) => format!("parse_e_{}(defs, {arg})?", rust_ident(e)),
        FieldDomain::Record(r) | FieldDomain::OptRecord { record: r, .. } => {
            format!("parse_r_{}(defs, {arg})?", rust_ident(r))
        }
        FieldDomain::Set { lo, hi } if bits => {
            parse_set_domain_expr(crate_name, arg, *lo, *hi, domains)
        }
        FieldDomain::Fun { lo, hi, value } => {
            parse_fun_domain_expr(crate_name, arg, *lo, *hi, value, domains, bits, depth)
        }
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            let inner_set = FieldDomain::Set {
                lo: *inner_lo,
                hi: *inner_hi,
            };
            parse_fun_domain_expr(
                crate_name, arg, *outer_lo, *outer_hi, &inner_set, domains, true, depth,
            )
        }
        FieldDomain::Seq { max_len, elem } => {
            let it = format!("it{depth}");
            let inner = parse_domain_expr(crate_name, &it, elem, domains, false, depth + 1);
            let elem_ty = crate::types::rust_emit::rust_type_for(elem, domains);
            let seq_ty = crate::types::rust_emit::seq_struct_name(*max_len, &elem_ty);
            format!(
                "{{ let items = parse_cons_list(defs, {arg}, |{it}| Ok({inner}))?; \
                   {crate_name}::{seq_ty}::try_from_slice(&items).ok_or_else(|| \"seq len\".to_owned())? }}"
            )
        }
        FieldDomain::Table { lo, hi, elem } => {
            let it = format!("it{depth}");
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(1);
            let inner = parse_domain_expr(crate_name, &it, elem, domains, false, depth + 1);
            format!(
                "{{ let items = parse_cons_list(defs, {arg}, |{it}| Ok({inner}))?; \
                   if items.len() != {len} {{ return Err(\"bad table len\".to_owned()); }} \
                   std::array::from_fn(|i| items[i]) }}"
            )
        }
        FieldDomain::Inductive(_) | FieldDomain::Set { .. } => {
            "return Err(\"unsupported domain in Text.v parser\".to_owned())".to_owned()
        }
    }
}

fn parse_set_domain_expr(
    crate_name: &str,
    arg: &str,
    lo: i64,
    hi: i64,
    domains: &CoreDomains,
) -> String {
    let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
    let bty = set_bits_rust_ty(domains);
    format!(
        "{{ let Sexpr::List(bxs) = resolve(defs, {arg}) else {{ return Err(\"expected st'\".to_owned()); }}; \
           if bxs.len() != 2 || !matches!(&bxs[0], Sexpr::Atom(t) if t == \"st'\") {{ return Err(\"bad st' arity or tag\".to_owned()); }} \
           let mask = parse_z(defs, &bxs[1])?; \
           let mask_u = u128::try_from(mask).map_err(|_| \"negative mask\".to_owned())?; \
           let mut valid_bits: u128 = 0; \
           let mut shifted: u128 = 0; \
           for x in {lo}_i64..={hi}_i64 {{ \
               if x >= 0 && x < 128 {{ \
                   let bit = 1_u128 << u32::try_from(x).unwrap_or(0); \
                   valid_bits |= bit; \
                   if (mask_u & bit) != 0 {{ shifted |= 1_u128 << u32::try_from(x - {lo}_i64).unwrap_or(0); }} \
               }} \
           }} \
           if (mask_u & !valid_bits) != 0 {{ return Err(\"Set mask has out-of-range bit\".to_owned()); }} \
           let raw_bits = {bty}::try_from(shifted).map_err(|_| \"Set bits overflow\".to_owned())?; \
           {crate_name}::Set::try_new(raw_bits, {w}).ok_or_else(|| \"Set domain check failed\".to_owned())? }}"
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "generates bounded fun/Set2D S-expression parser with depth-unique closure binders"
)]
fn parse_fun_domain_expr(
    crate_name: &str,
    arg: &str,
    lo: i64,
    hi: i64,
    value: &FieldDomain,
    domains: &CoreDomains,
    bits: bool,
    depth: usize,
) -> String {
    let it = format!("it{depth}");
    let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(1);
    let inner = parse_domain_expr(crate_name, &it, value, domains, bits, depth + 1);
    format!(
        "{{ let Sexpr::List(fxs) = resolve(defs, {arg}) else {{ return Err(\"expected fun helper\".to_owned()); }}; \
           if fxs.len() != 3 {{ return Err(\"bad fun helper arity\".to_owned()); }} \
           let d = {{ let {it} = &fxs[1]; {inner} }}; \
           let rest = parse_cons_list(defs, &fxs[2], |{it}| Ok({inner}))?; \
           if rest.len() + 1 != {len} {{ return Err(\"bad fun helper length\".to_owned()); }} \
           let mut out = [d; {len}]; \
           for (i, v) in rest.into_iter().enumerate() {{ out[i + 1] = v; }} \
           out }}"
    )
}

fn parse_hist_leaf(arg: &str, elem: &HistoryElem) -> String {
    match elem {
        HistoryElem::IntRange { .. } => format!("parse_z(defs, {arg})?"),
        HistoryElem::Bool => format!("parse_b(defs, {arg})?"),
        HistoryElem::Enum(e) => format!("parse_e_{}(defs, {arg})?", rust_ident(e)),
        HistoryElem::Record(r) => format!("parse_r_{}(defs, {arg})?", rust_ident(r)),
        HistoryElem::Pair(a, b) => format!(
            "{{ let Sexpr::List(ps) = resolve(defs, {arg}) else {{ return Err(\"expected pair\".to_owned()); }}; \
               if ps.len() != 3 {{ return Err(\"bad pair arity\".to_owned()); }} \
               ({}, {}) }}",
            parse_hist_leaf("&ps[1]", a),
            parse_hist_leaf("&ps[2]", b)
        ),
        HistoryElem::Triple(a, b, c) => format!(
            "{{ let Sexpr::List(ps) = resolve(defs, {arg}) else {{ return Err(\"expected triple\".to_owned()); }}; \
               if ps.len() != 3 {{ return Err(\"bad triple arity\".to_owned()); }} \
               let Sexpr::List(ab) = resolve(defs, &ps[1]) else {{ return Err(\"expected inner pair\".to_owned()); }}; \
               if ab.len() != 3 {{ return Err(\"bad inner pair arity\".to_owned()); }} \
               (({}, {}), {}) }}",
            parse_hist_leaf("&ab[1]", a),
            parse_hist_leaf("&ab[2]", b),
            parse_hist_leaf("&ps[2]", c)
        ),
    }
}

fn emit_hist_parsers(out: &mut String, schema: &ClusterSchema) {
    for (k, hist) in schema.histories().iter().enumerate() {
        let dedup = if hist.is_set() {
            "v.sort(); v.dedup(); "
        } else {
            ""
        };
        let leaf = match hist.elem() {
            HistoryElem::Pair(a, b) => format!(
                "{{ let mut v = Vec::new(); let mut cur = resolve(defs, e0); \
                   loop {{ if is_nil_atom(defs, cur) {{ {dedup}break Ok(v); }} \
                   let Sexpr::List(xs) = cur else {{ break Err(\"bad pair list\".to_owned()); }}; \
                   if xs.len() != 4 {{ break Err(\"bad C pair arity\".to_owned()); }} \
                   v.push(({}, {})); cur = resolve(defs, &xs[3]); }} }}",
                parse_hist_leaf("&xs[1]", a),
                parse_hist_leaf("&xs[2]", b)
            ),
            HistoryElem::Triple(a, b, c) => format!(
                "{{ let mut v = Vec::new(); let mut cur = resolve(defs, e0); \
                   loop {{ if is_nil_atom(defs, cur) {{ {dedup}break Ok(v); }} \
                   let Sexpr::List(xs) = cur else {{ break Err(\"bad triple list\".to_owned()); }}; \
                   if xs.len() != 5 {{ break Err(\"bad C triple arity\".to_owned()); }} \
                   v.push((({}, {}), {})); cur = resolve(defs, &xs[4]); }} }}",
                parse_hist_leaf("&xs[1]", a),
                parse_hist_leaf("&xs[2]", b),
                parse_hist_leaf("&xs[3]", c)
            ),
            other @ (HistoryElem::IntRange { .. }
            | HistoryElem::Bool
            | HistoryElem::Enum(_)
            | HistoryElem::Record(_)) => {
                let item = parse_hist_leaf("it0", other);
                let item_body = item.strip_suffix('?').unwrap_or(&item);
                let mut_kw = if hist.is_set() { "mut " } else { "" };
                if item.ends_with('?') {
                    format!(
                        "{{ let {mut_kw}v = parse_cons_list(defs, e0, |it0| {item_body})?; {dedup}Ok(v) }}"
                    )
                } else {
                    format!(
                        "{{ let {mut_kw}v = parse_cons_list(defs, e0, |it0| Ok({item}))?; {dedup}Ok(v) }}"
                    )
                }
            }
        };
        let mut expr = leaf;
        let mut cur_depth = 0usize;
        for idx in hist.indices().iter().rev() {
            cur_depth += 1;
            let len = usize::try_from((idx.hi() - idx.lo() + 1).max(0)).unwrap_or(1);
            let outer_var = format!("e{cur_depth}");
            let inner_var = format!("e{}", cur_depth - 1);
            expr = format!(
                "{{ let rows = parse_cons_list(defs, {outer_var}, |{inner_var}| {expr})?; \
                   if rows.len() != {len} {{ return Err(\"bad hist index len\".to_owned()); }} \
                   Ok(std::array::from_fn(|i| rows[i].clone())) }}"
            );
        }
        let top_var = format!("e{cur_depth}");
        let h_ty = hist_rust_ty(hist);
        out.push_str(&format!(
            "fn parse_hist_{k}(defs: &BTreeMap<String, Sexpr>, {top_var}: &Sexpr) -> Result<{h_ty}, String> {{\n    {expr}\n}}\n\n"
        ));
    }
}
