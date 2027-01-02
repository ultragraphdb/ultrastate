// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `inside_<R>'`, `inside_Message'`, and `inside_Node'` into `Text.v`.

use std::collections::BTreeSet;

use super::super::lemmas_emit::helpers::format_z;
use super::inside_state::{emit_history_only_record_inside, emit_state_inside};
use crate::{
    ClusterSchema, CoreDomains, CoreShape, FieldDomain, HistoryElem, PrintedCluster, PrintedDef,
    PrintedSpec,
};

pub(super) fn emit_inside_section(
    out: &mut String,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) {
    let mut rec_ok_tactics = Vec::new();
    let mut emitted_recs = BTreeSet::new();
    for (rec_name, fields) in domains.all_records() {
        if rec_name == "Node" {
            continue;
        }
        emit_record_inside(out, domains, rec_name, fields);
        rec_ok_tactics.push(format!("apply inside_{rec_name}_ok"));
        let _ins = emitted_recs.insert(rec_name.clone());
    }
    for hist in schema.histories() {
        collect_history_records(hist.elem(), &mut |rname| {
            if emitted_recs.contains(rname) {
                return;
            }
            if let Some(PrintedDef::Definition { body, .. }) =
                cluster.spec_defs().get(&format!("{rname}OK"))
            {
                emit_history_only_record_inside(out, spec, cluster, domains, rname, body);
                rec_ok_tactics.push(format!("apply inside_{rname}_ok"));
                let _ins = emitted_recs.insert(rname.to_owned());
            }
        });
    }
    emit_message_inside(out, shape, domains, &rec_ok_tactics);
    emit_node_inside(out, domains, schema, &rec_ok_tactics);
    emit_state_inside(out, schema, &emitted_recs);
}

fn collect_history_records<F: FnMut(&str)>(elem: &HistoryElem, f: &mut F) {
    match elem {
        HistoryElem::Record(r) => f(r),
        HistoryElem::Pair(a, b) => {
            collect_history_records(a, f);
            collect_history_records(b, f);
        }
        HistoryElem::Triple(a, b, c) => {
            collect_history_records(a, f);
            collect_history_records(b, f);
            collect_history_records(c, f);
        }
        HistoryElem::IntRange { .. } | HistoryElem::Bool | HistoryElem::Enum(_) => {}
    }
}

pub(super) fn join_andb_right(parts: &[String]) -> String {
    let Some((last, rest)) = parts.split_last() else {
        return "true".to_owned();
    };
    let mut acc = last.clone();
    for p in rest.iter().rev() {
        acc = format!("({p} && {acc})");
    }
    acc
}

fn is_unconstrained_field(dom: &FieldDomain) -> bool {
    matches!(dom, FieldDomain::Bool | FieldDomain::Enum(_))
}

fn emit_record_inside(
    out: &mut String,
    domains: &CoreDomains,
    rec_name: &str,
    fields: &[(String, FieldDomain)],
) {
    let opt = domains.opt_record(rec_name).and_then(|d| match d {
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
    });
    let body = if let Some((flag, absent_const)) = opt {
        let mut true_parts = Vec::new();
        for (f, d) in fields {
            if f != flag && !is_unconstrained_field(d) {
                true_parts.push(domain_bool_expr(&format!("({f} a)"), d, 0, false));
            }
        }
        let true_body = join_andb_right(&true_parts);
        format!(
            "(negb ({flag} a) || {true_body}) && (negb (negb ({flag} a)) || {rec_name}_eqb a {absent_const})"
        )
    } else {
        let parts: Vec<String> = fields
            .iter()
            .filter(|(_, d)| !is_unconstrained_field(d))
            .map(|(f, d)| domain_bool_expr(&format!("({f} a)"), d, 0, false))
            .collect();
        join_andb_right(&parts)
    };
    let eqb_hint = if opt.is_some() {
        format!("first [ apply {rec_name}_eqb_ok | fail ]")
    } else {
        "fail".to_owned()
    };
    out.push_str(&format!(
        "Definition inside_{rec_name}' (a : {rec_name}) : bool := {body}.\n\
         Lemma inside_{rec_name}_ok : forall a, decides ({rec_name}OK a) (inside_{rec_name}' a).\n\
         Proof. intros a. unfold {rec_name}OK, inside_{rec_name}'. written_by ltac:({eqb_hint}). Qed.\n\n"
    ));
}

fn emit_message_inside(
    out: &mut String,
    shape: &CoreShape,
    domains: &CoreDomains,
    rec_ok_tactics: &[String],
) {
    let Some(msg) = shape.message() else {
        return;
    };
    let msg_vars = domains.all_inductives().get("Message");
    let mut arms = Vec::with_capacity(msg.variants().len());
    for v in msg.variants() {
        let vname = v.name();
        let args = msg_vars
            .and_then(|vs| {
                vs.iter()
                    .find(|(n, _)| n == vname)
                    .map(|(_, a)| a.as_slice())
            })
            .or_else(|| {
                shape
                    .event_map()
                    .get(vname)
                    .and_then(|ev| domains.event_args(ev))
            })
            .unwrap_or(&[]);
        let binders: Vec<String> = (0..args.len()).map(|i| format!("a{i}")).collect();
        let mut checks = Vec::new();
        for (i, (_, d)) in args.iter().enumerate() {
            if is_unconstrained_field(d) {
                continue;
            }
            if let FieldDomain::Table { lo, hi, elem } = d {
                checks.push(format!(
                    "(Nat.eqb (length a{i}) (length (zr {} {})))",
                    format_z(*lo),
                    format_z(*hi)
                ));
                if !is_unconstrained_field(elem) {
                    checks.push(format!(
                        "(forallb (fun x_0 => {}) a{i})",
                        domain_bool_expr("x_0", elem, 1, false)
                    ));
                }
            } else {
                checks.push(domain_bool_expr(&format!("a{i}"), d, 0, false));
            }
        }
        let pat = if binders.is_empty() {
            vname.to_owned()
        } else {
            format!("{vname} {}", binders.join(" "))
        };
        let body = join_andb_right(&checks);
        arms.push(format!("| {pat} => {body}"));
    }
    let ok_tac = if rec_ok_tactics.is_empty() {
        "fail".to_owned()
    } else {
        format!("first [ {} ]", rec_ok_tactics.join(" | "))
    };
    out.push_str(&format!(
        "Definition inside_Message' (m : Message) : bool :=\n  match m with\n  {}\n  end.\n\
         Lemma inside_Message_ok : forall m, decides (MessageOK m) (inside_Message' m).\n\
         Proof. intros m. destruct m; unfold MessageOK, inside_Message'; written_by ltac:({ok_tac}). Qed.\n\n",
        arms.join("\n  ")
    ));
}

fn emit_node_inside(
    out: &mut String,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    rec_ok_tactics: &[String],
) {
    let fields = domains.record_fields("Node").unwrap_or(&[]);
    let has_bits = schema.node_has_bits();
    let (arg_ty, ok_lhs) = if has_bits {
        ("Node'", "NodeOK (read_Node' n)")
    } else {
        ("Node", "NodeOK n")
    };
    let checks: Vec<String> = fields
        .iter()
        .filter(|(_, d)| !is_unconstrained_field(d))
        .map(|(f, d)| {
            let acc = if has_bits {
                format!("({f}' n)")
            } else {
                format!("({f} n)")
            };
            domain_bool_expr(&acc, d, 0, has_bits)
        })
        .collect();
    let ok_tac = if rec_ok_tactics.is_empty() {
        "fail".to_owned()
    } else {
        format!("first [ {} ]", rec_ok_tactics.join(" | "))
    };
    let unfold_read = if has_bits { ", read_Node'" } else { "" };
    out.push_str(&format!(
        "Definition inside_Node' (n : {arg_ty}) : bool :=\n  {}.\n\
         Lemma inside_Node_ok : forall n, decides ({ok_lhs}) (inside_Node' n).\n\
         Proof. intros n. unfold NodeOK, inside_Node'{unfold_read}. cbn. written_by ltac:({ok_tac}). Qed.\n\n",
        join_andb_right(&checks)
    ));
}

fn domain_bool_expr(expr: &str, dom: &FieldDomain, depth: usize, bits: bool) -> String {
    let v = format!("x_{depth}");
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let base = format!(
                "(({} <=? {expr}) && ({expr} <=? {}))",
                format_z(*lo),
                format_z(*hi)
            );
            if let Some(c) = extra.filter(|c| *c < *lo || *c > *hi) {
                format!("({base} || ({expr} =? {}))", format_z(c))
            } else {
                base
            }
        }
        FieldDomain::Bool | FieldDomain::Enum(_) => "true".to_owned(),
        FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("(inside_{n}' {expr})"),
        FieldDomain::Fun { lo, hi, value } => format!(
            "(forallb (fun {v} => {}) (zr {} {}))",
            domain_bool_expr(&format!("({expr} {v})"), value, depth + 1, bits),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => set_bool_expr(expr, *lo, *hi, bits),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => {
            if bits {
                format!(
                    "(forallb (fun {v} => bits_within {} {} ({expr} {v})) (zr {} {}))",
                    format_z(*inner_lo),
                    format_z(*inner_hi),
                    format_z(*outer_lo),
                    format_z(*outer_hi)
                )
            } else {
                "true".to_owned()
            }
        }
        FieldDomain::Seq { max_len, elem } => {
            seq_bool_expr(expr, *max_len, elem, &v, depth + 1, bits)
        }
        FieldDomain::Table { lo, hi, elem } => {
            table_bool_expr(expr, *lo, *hi, elem, &v, depth + 1, bits)
        }
    }
}

fn set_bool_expr(expr: &str, lo: i64, hi: i64, bits: bool) -> String {
    if bits {
        format!("(bits_within {} {} {expr})", format_z(lo), format_z(hi))
    } else {
        "true".to_owned()
    }
}

fn seq_bool_expr(
    expr: &str,
    max_len: usize,
    elem: &FieldDomain,
    v: &str,
    next_depth: usize,
    bits: bool,
) -> String {
    if is_unconstrained_field(elem) {
        format!("(len {expr} <=? {max_len})")
    } else {
        format!(
            "((len {expr} <=? {max_len}) && forallb (fun {v} => {}) {expr})",
            domain_bool_expr(v, elem, next_depth, bits)
        )
    }
}

fn table_bool_expr(
    expr: &str,
    lo: i64,
    hi: i64,
    elem: &FieldDomain,
    v: &str,
    next_depth: usize,
    bits: bool,
) -> String {
    if is_unconstrained_field(elem) {
        format!(
            "(Nat.eqb (length {expr}) (length (zr {} {})))",
            format_z(lo),
            format_z(hi)
        )
    } else {
        format!(
            "(Nat.eqb (length {expr}) (length (zr {} {})) && forallb (fun {v} => {}) {expr})",
            format_z(lo),
            format_z(hi),
            domain_bool_expr(v, elem, next_depth, bits)
        )
    }
}
