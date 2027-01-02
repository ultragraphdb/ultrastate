// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Node'`, `read_Node'`, `L<i>'`/`N<i>'`/`C<i>'`, `f_Node_<f>'`, `State'`, `read'`,
//! `H_<h>'`, `Change'`, and `after'` into `Text.v`.

use super::super::lemmas_emit::helpers::{format_z, rocq_raw_type};
use crate::{
    ClusterSchema, CoreDomains, CoreShape, FieldDomain, HistoryField, ListElemShape,
    PrintedCluster, PrintedDef, RustGenError,
};

pub(super) fn emit_types_and_read(
    out: &mut String,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Result<(), RustGenError> {
    let node_ty = if schema.node_has_bits() {
        emit_node_prime(out, shape, domains);
        "Node'"
    } else {
        "Node"
    };
    emit_list_helpers(out, schema);
    emit_fun_helpers(out, domains, schema);
    emit_state_and_read(out, cluster, schema, node_ty)?;
    emit_change_and_after(out, cluster, schema, node_ty)?;
    Ok(())
}

fn emit_node_prime(out: &mut String, shape: &CoreShape, domains: &CoreDomains) {
    let node_fields = domains.record_fields("Node").unwrap_or(&[]);
    let ctor = shape.node().constructor();
    let mut fields = Vec::with_capacity(node_fields.len());
    let mut read_args = Vec::with_capacity(node_fields.len());
    for (fname, dom) in node_fields {
        let fty = node_prime_field_ty(dom);
        fields.push(format!("{fname}' : {fty}"));
        let arg = match dom {
            FieldDomain::Set { .. } => format!("(holds ({fname}' n))"),
            FieldDomain::Set2D { .. } => format!("(fun x => holds ({fname}' n x))"),
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::OptRecord { .. }
            | FieldDomain::Inductive(_)
            | FieldDomain::Fun { .. }
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. } => format!("({fname}' n)"),
        };
        read_args.push(arg);
    }
    out.push_str(&format!(
        "Record Node' := mkNode' {{ {} }}.\n\
         Definition read_Node' (n : Node') : Node :=\n  {ctor} {}.\n\n",
        fields.join("; "),
        read_args.join(" ")
    ));
}

pub(super) fn node_prime_field_ty(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Set { .. } => "Bits".to_owned(),
        FieldDomain::Set2D { .. } => "Z -> Bits".to_owned(),
        FieldDomain::Fun { value, .. } => format!("Z -> {}", node_prime_field_ty(value)),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => rocq_raw_type(dom),
    }
}

fn emit_list_helpers(out: &mut String, schema: &ClusterSchema) {
    for entry in schema.list_types().entries() {
        let id = entry.id();
        let elem_ty = entry.elem_gallina_type();
        out.push_str(&format!("Definition L{id}' := list {elem_ty}.\n"));
        out.push_str(&format!("Definition N{id}' : L{id}' := [].\n"));
        let cons = match entry.shape() {
            ListElemShape::Single(t) => {
                format!("Definition C{id}' (a : {t}) (r : L{id}') : L{id}' := cons a r.\n")
            }
            ListElemShape::Pair(a, b) => {
                format!("Definition C{id}' (a : {a}) (b : {b}) (r : L{id}') : L{id}' := cons (a, b) r.\n")
            }
            ListElemShape::Triple(a, b, c) => {
                format!(
                    "Definition C{id}' (a : {a}) (b : {b}) (c : {c}) (r : L{id}') : L{id}' := cons ((a, b), c) r.\n"
                )
            }
        };
        out.push_str(&cons);
    }
    out.push('\n');
}

fn emit_fun_helpers(out: &mut String, domains: &CoreDomains, schema: &ClusterSchema) {
    let Some(node_fields) = domains.record_fields("Node") else {
        return;
    };
    let mut emitted_any = false;
    for (fname, dom) in node_fields {
        match dom {
            FieldDomain::Fun { lo, value, .. } => {
                let vty = node_prime_field_ty(value);
                if let Some(id) = schema.list_types().single_id(&vty) {
                    out.push_str(&format!(
                        "Definition f_Node_{fname}' (d : {vty}) (xs : L{id}') (x : Z) : {vty} := look d {} (d :: xs) x.\n",
                        format_z(*lo)
                    ));
                    emitted_any = true;
                }
            }
            FieldDomain::Set2D { outer_lo, .. } => {
                if let Some(id) = schema.list_types().single_id("Bits") {
                    out.push_str(&format!(
                        "Definition f_Node_{fname}' (d : Bits) (xs : L{id}') (x : Z) : Bits := look d {} (d :: xs) x.\n",
                        format_z(*outer_lo)
                    ));
                    emitted_any = true;
                }
            }
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::OptRecord { .. }
            | FieldDomain::Inductive(_)
            | FieldDomain::Set { .. }
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. } => {}
        }
    }
    if emitted_any {
        out.push('\n');
    }
}

pub(super) fn history_text_type(
    schema: &ClusterSchema,
    hist: &HistoryField,
) -> Result<String, RustGenError> {
    let elem_shape = match hist.elem() {
        crate::HistoryElem::IntRange { .. } => ListElemShape::Single("Z".to_owned()),
        crate::HistoryElem::Bool => ListElemShape::Single("bool".to_owned()),
        crate::HistoryElem::Enum(n) | crate::HistoryElem::Record(n) => {
            ListElemShape::Single(n.clone())
        }
        crate::HistoryElem::Pair(a, b) => ListElemShape::Pair(a.gallina_type(), b.gallina_type()),
        crate::HistoryElem::Triple(a, b, c) => {
            ListElemShape::Triple(a.gallina_type(), b.gallina_type(), c.gallina_type())
        }
    };
    let mut id = schema
        .list_types()
        .get(&elem_shape)
        .ok_or_else(|| RustGenError::at(hist.name(), "missing list type for history element"))?;
    let mut ty = format!("L{id}'");
    for _ in hist.indices() {
        id = schema
            .list_types()
            .single_id(&ty)
            .ok_or_else(|| RustGenError::at(hist.name(), "missing outer list type for history"))?;
        ty = format!("L{id}'");
    }
    Ok(ty)
}

pub(super) fn read_history_expr(hist: &HistoryField, var: &str) -> String {
    let indices = hist.indices();
    if indices.is_empty() {
        return var.to_owned();
    }
    let binders: Vec<String> = (0..indices.len()).map(|i| format!("q{i}")).collect();
    let mut expr = var.to_owned();
    for (idx, q) in indices.iter().zip(&binders) {
        expr = format!("(look [] {} {expr} {q})", format_z(idx.lo()));
    }
    format!("(fun {} => {expr})", binders.join(" "))
}

fn state_x_ctor(cluster: &PrintedCluster) -> &str {
    match cluster.exec_defs().get("StateX") {
        Some(PrintedDef::Record(r)) => r.constructor(),
        _ => "mkStateX",
    }
}

fn emit_state_and_read(
    out: &mut String,
    cluster: &PrintedCluster,
    schema: &ClusterSchema,
    node_ty: &str,
) -> Result<(), RustGenError> {
    let ns_id = schema
        .list_types()
        .single_id(node_ty)
        .ok_or_else(|| RustGenError::at("Text.v", "missing Node list type"))?;
    let ms_id = schema
        .list_types()
        .single_id("Message")
        .ok_or_else(|| RustGenError::at("Text.v", "missing Message list type"))?;
    let sx_ctor = state_x_ctor(cluster);
    let mut state_args = vec![
        format!("(n0 : {node_ty})"),
        format!("(ns : L{ns_id}')"),
        format!("(ms : L{ms_id}')"),
    ];
    let mut match_vars = vec!["n0".to_owned(), "ns".to_owned(), "ms".to_owned()];
    let mut hist_reads = Vec::with_capacity(schema.histories().len());
    for (i, hist) in schema.histories().iter().enumerate() {
        let hv = format!("h{i}");
        let hty = history_text_type(schema, hist)?;
        state_args.push(format!("({hv} : {hty})"));
        match_vars.push(hv.clone());
        hist_reads.push(read_history_expr(hist, &hv));
    }
    let nodes_read = if schema.node_has_bits() {
        "(fun q => read_Node' (look n0 0 (n0 :: ns) q))"
    } else {
        "(fun q => look n0 0 (n0 :: ns) q)"
    };
    let hist_suffix = if hist_reads.is_empty() {
        String::new()
    } else {
        format!(" {}", hist_reads.join(" "))
    };
    out.push_str(&format!(
        "Inductive State' := state' {}.\n\
         Definition read' (w : State') : StateX :=\n  \
           match w with\n  \
           | state' {} => {sx_ctor} {nodes_read} ms{hist_suffix}\n  \
           end.\n\n",
        state_args.join(" "),
        match_vars.join(" ")
    ));
    Ok(())
}

fn emit_change_and_after(
    out: &mut String,
    cluster: &PrintedCluster,
    schema: &ClusterSchema,
    node_ty: &str,
) -> Result<(), RustGenError> {
    let ms_id = schema
        .list_types()
        .single_id("Message")
        .ok_or_else(|| RustGenError::at("Text.v", "missing Message list type"))?;
    let sx_ctor = state_x_ctor(cluster);
    let mut ch_args = vec![
        "(p : Z)".to_owned(),
        format!("(n : {node_ty})"),
        format!("(sent : L{ms_id}')"),
    ];
    let mut ch_vars = vec!["p".to_owned(), "n".to_owned(), "sent".to_owned()];
    let mut after_hists = Vec::with_capacity(schema.histories().len());
    for (i, hist) in schema.histories().iter().enumerate() {
        let hn = hist.name();
        let hty = history_text_type(schema, hist)?;
        out.push_str(&format!(
            "Inductive H_{hn}' := Kept_{hn}' | Now_{hn}' (v : {hty}).\n"
        ));
        let dv = format!("d{i}");
        ch_args.push(format!("({dv} : H_{hn}')"));
        ch_vars.push(dv.clone());
        let hx = hist.x_name();
        let rval = read_history_expr(hist, "v");
        after_hists.push(format!(
            "(match {dv} with Kept_{hn}' => {hx} x | Now_{hn}' v => {rval} end)"
        ));
    }
    ch_args.push("(rest : Changes')".to_owned());
    ch_vars.push("rest".to_owned());
    let nodes_x = schema.nodes_x_field();
    let net_x = schema.net_x_field();
    let node_expr = if schema.node_has_bits() {
        "(read_Node' n)"
    } else {
        "n"
    };
    let hist_suffix = if after_hists.is_empty() {
        String::new()
    } else {
        format!(" {}", after_hists.join(" "))
    };
    out.push_str(&format!(
        "Inductive Changes' := NoMore' | Change' {}.\n\
         Fixpoint after' (x : StateX) (d : Changes') : list StateX :=\n  \
           match d with\n  \
           | NoMore' => []\n  \
           | Change' {} => {sx_ctor} (upd ({nodes_x} x) p {node_expr}) ({net_x} x ++ sent){hist_suffix} :: after' x rest\n  \
           end.\n\n",
        ch_args.join(" "),
        ch_vars.join(" ")
    ));
    Ok(())
}
