// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates Gallina formatters, `emit_init_v()`, and chunked `emit_cases_<Arm>()` inside
//! `src/bin/check.rs`.

use super::enumerate::{
    enumerate_domain_expr, find_record_ctor, fmt_value_expr, format_instance_expr,
};
use super::fillings::two_fillings_expr;
use super::ArmCasePlan;
use crate::{to_snake_case, CoreDomains, CoreShape, FieldDomain, PrintedSpec, RustGenError};

pub(super) fn append_formatters(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    let instance = format_instance_expr(shape, domains);
    out.push_str(&format!("const SPEC_INSTANCE: &str = \"{instance}\";\n\n"));
    for (name, variants) in domains.all_enums() {
        out.push_str(&format!(
            "fn fmt_{}(v: {crate_name}::{name}) -> &'static str {{\n    match v {{\n",
            to_snake_case(name)
        ));
        for v in variants {
            let rv = domains.names().rust_variant(name, v);
            out.push_str(&format!("        {crate_name}::{name}::{rv} => \"{v}\",\n"));
        }
        out.push_str("    }\n}\n\n");
    }
    for (name, fields) in domains.all_records() {
        let ctor = find_record_ctor(spec, shape, name);
        let parts: Vec<String> = fields
            .iter()
            .map(|(f, d)| {
                let rf = domains.names().rust_field(name, f);
                fmt_value_expr(&format!("v.{rf}()"), d)
            })
            .collect();
        let fmt_str = vec!["{}"; parts.len()].join(" ");
        out.push_str(&format!(
            "fn fmt_{}(v: {crate_name}::{name}) -> String {{\n    format!(\"({ctor} {fmt_str})\", {})\n}}\n\n",
            to_snake_case(name),
            parts.join(", ")
        ));
    }
    for (name, variants) in domains.all_inductives() {
        emit_payload_fmt(out, crate_name, name, variants, domains);
    }
    if shape
        .event()
        .variants()
        .iter()
        .any(|v| !v.params().is_empty())
    {
        let mut ev_vars = Vec::new();
        for v in shape.event().variants() {
            let args = domains
                .event_args(v.name())
                .ok_or_else(|| {
                    RustGenError::at("Event", format!("missing args for `{}`", v.name()))
                })?
                .to_vec();
            ev_vars.push((v.name().to_owned(), args));
        }
        emit_payload_fmt(out, crate_name, "Event", &ev_vars, domains);
    }
    let out_elem = shape.out_elem_type();
    let out_fmt = format!("fmt_{}", to_snake_case(out_elem));
    if domains.max_out_len() <= 1 {
        out.push_str(&format!(
            "fn fmt_node_out(v: {crate_name}::NodeOut) -> String {{\n\
                 let xs = match v.out() {{ Some(x) => format!(\"[{{}}]\", {out_fmt}(x)), None => \"[]\".to_owned() }};\n\
                 format!(\"({} {{}} {{xs}})\", fmt_node(v.node()))\n\
             }}\n\n",
            shape.node_out_ctor()
        ));
    } else {
        out.push_str(&format!(
            "fn fmt_node_out(v: {crate_name}::NodeOut) -> String {{\n\
                 let items: Vec<String> = v.out().as_slice().iter().copied().map({out_fmt}).collect();\n\
                 format!(\"({} {{}} [{{}}])\", fmt_node(v.node()), items.join(\"; \"))\n\
             }}\n\n",
            shape.node_out_ctor()
        ));
    }
    Ok(())
}

fn emit_payload_fmt(
    out: &mut String,
    crate_name: &str,
    name: &str,
    variants: &[(String, Vec<(String, FieldDomain)>)],
    domains: &CoreDomains,
) {
    out.push_str(&format!(
        "fn fmt_{}(v: {crate_name}::{name}) -> String {{\n    match v.case() {{\n",
        to_snake_case(name)
    ));
    for (vname, args) in variants {
        let rv = domains.names().rust_variant(name, vname);
        if args.is_empty() {
            out.push_str(&format!(
                "        {crate_name}::{name}Case::{rv} => \"{vname}\".to_owned(),\n"
            ));
        } else {
            let binds: Vec<String> = args
                .iter()
                .map(|(a, _)| domains.names().rust_variant_arg(name, vname, a))
                .collect();
            let fmts: Vec<String> = args
                .iter()
                .zip(binds.iter())
                .map(|((_, d), b)| fmt_value_expr(b, d))
                .collect();
            let ph = vec!["{}"; fmts.len()].join(" ");
            out.push_str(&format!(
                "        {crate_name}::{name}Case::{rv} {{ {} }} => format!(\"({vname} {ph})\", {}),\n",
                binds.join(", "),
                fmts.join(", ")
            ));
        }
    }
    out.push_str("    }\n}\n\n");
}

pub(super) fn append_init_and_arms(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    plans: &[ArmCasePlan],
) -> Result<(), RustGenError> {
    out.push_str(
        "fn emit_init_v() -> String {\n\
             let mut entries: Vec<String> = Vec::new();\n",
    );
    if let Some(param_dom) = domains.init_param_domain() {
        let vals = enumerate_domain_expr(crate_name, param_dom, spec, domains)?;
        out.push_str(&format!(
            "    for p in {vals} {{\n\
                 let n = {crate_name}::init_node(p);\n\
                 entries.push(format!(\"({{}}, {{}})\", gz(i64::from(p)), fmt_node(n)));\n\
             }}\n"
        ));
    } else {
        out.push_str(&format!(
            "    entries.push(fmt_node({crate_name}::init_node()));\n"
        ));
    }
    let init_type = if domains.init_param_domain().is_some() {
        "list (Z * Node)"
    } else {
        "list Node"
    };
    let init_check = if domains.init_param_domain().is_some() {
        "fun '(p, n) => node_eqb (InitNode p) n"
    } else {
        "fun n => node_eqb InitNode n"
    };
    out.push_str(&format!(
        "    format!(\n\
             \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
              From Proof Require Import Spec Names.\\n\\\n\
              Import ListNotations.\\n\\\n\
              Open Scope Z_scope.\\n\\\n\
              Local Instance _inst : Constants := {{SPEC_INSTANCE}}.\\n\\n\\\n\
              Definition init_cases : {init_type} := [\\n  {{}}\\n].\\n\\n\\\n\
              Lemma init_ok : forallb ({init_check}) init_cases = true.\\n\\\n\
              Proof. vm_compute. reflexivity. Qed.\\n\",\n\
             entries.join(\";\\n  \")\n\
         )\n}}\n\n"
    ));

    for plan in plans {
        append_arm_emitter(out, crate_name, spec, shape, domains, plan)?;
    }
    Ok(())
}

fn append_arm_emitter(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    plan: &ArmCasePlan,
) -> Result<(), RustGenError> {
    let arm = &plan.arm;
    let snake = to_snake_case(arm);
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let ev_args = domains.event_args(arm).unwrap_or(&[]);
    let is_payload = shape
        .event()
        .variants()
        .iter()
        .any(|v| !v.params().is_empty());

    out.push_str(&format!(
        "fn emit_cases_{snake}() -> String {{\n\
             let mut cases: Vec<String> = Vec::new();\n"
    ));
    let mut indent = 1usize;
    emit_key_loops(
        out,
        crate_name,
        spec,
        domains,
        plan,
        node_fields,
        ev_args,
        &mut indent,
    )?;
    let fill_count = if plan.is_cover2 { 2 } else { 1 };
    let fill_var = if plan.is_cover2 && !plan.unread_fields.is_empty() {
        "fill_idx"
    } else {
        "_fill_idx"
    };
    out.push_str(&format!(
        "{}for {fill_var} in 0usize..{fill_count} {{\n",
        "    ".repeat(indent)
    ));
    indent += 1;
    let pad = "    ".repeat(indent);
    emit_arm_body(
        out,
        crate_name,
        spec,
        domains,
        plan,
        node_fields,
        ev_args,
        is_payload,
        &pad,
    )?;
    let close_count = plan.read_fields.len() + ev_args.len() + 1;
    for _ in 0..close_count {
        indent -= 1;
        out.push_str(&format!("{}}}\n", "    ".repeat(indent)));
    }
    emit_chunk_footer(out, arm);
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "key loop emitter forwards spec, crate metadata, domain tables, plan, event args, and indent"
)]
fn emit_key_loops(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
    plan: &ArmCasePlan,
    node_fields: &[(String, FieldDomain)],
    ev_args: &[(String, FieldDomain)],
    indent: &mut usize,
) -> Result<(), RustGenError> {
    for fname in &plan.read_fields {
        let (_, fdom) = node_fields
            .iter()
            .find(|(k, _)| k == fname)
            .ok_or_else(|| RustGenError::at("Node", format!("missing `{fname}`")))?;
        let rf = domains.names().rust_field("Node", fname);
        let vals = enumerate_domain_expr(crate_name, fdom, spec, domains)?;
        out.push_str(&format!(
            "{}for n_{rf} in {vals} {{\n",
            "    ".repeat(*indent)
        ));
        *indent += 1;
    }
    for (aname, adom) in ev_args {
        let ra = domains.names().rust_variant_arg("Event", &plan.arm, aname);
        let vals = enumerate_domain_expr(crate_name, adom, spec, domains)?;
        out.push_str(&format!(
            "{}for e_{ra} in {vals} {{\n",
            "    ".repeat(*indent)
        ));
        *indent += 1;
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "arm body emitter forwards spec, crate metadata, domain tables, plan, event args, and indentation"
)]
fn emit_arm_body(
    out: &mut String,
    crate_name: &str,
    spec: &PrintedSpec,
    domains: &CoreDomains,
    plan: &ArmCasePlan,
    node_fields: &[(String, FieldDomain)],
    ev_args: &[(String, FieldDomain)],
    is_payload: bool,
    pad: &str,
) -> Result<(), RustGenError> {
    let arm = &plan.arm;
    let snake = to_snake_case(arm);
    for fname in &plan.unread_fields {
        let (_, fdom) = node_fields
            .iter()
            .find(|(k, _)| k == fname)
            .ok_or_else(|| RustGenError::at("Node", format!("missing `{fname}`")))?;
        let rf = domains.names().rust_field("Node", fname);
        let (f0, f1) = two_fillings_expr(crate_name, fdom, spec, domains)?;
        if plan.is_cover2 {
            out.push_str(&format!(
                "{pad}let n_{rf} = if fill_idx == 0 {{ {f0} }} else {{ {f1} }};\n"
            ));
        } else {
            out.push_str(&format!("{pad}let n_{rf} = {f0};\n"));
        }
    }
    let node_inits: Vec<String> = node_fields
        .iter()
        .map(|(f, _)| format!("n_{}", domains.names().rust_field("Node", f)))
        .collect();
    out.push_str(&format!(
        "{pad}let Some(node) = {crate_name}::Node::try_new({}) else {{ continue; }};\n",
        node_inits.join(", ")
    ));
    let ev_ctor = if !is_payload {
        format!(
            "{crate_name}::Event::{}",
            domains.names().rust_variant("Event", arm)
        )
    } else if ev_args.is_empty() {
        format!("{crate_name}::Event::{snake}()")
    } else {
        let call_args: Vec<String> = ev_args
            .iter()
            .map(|(a, _)| format!("e_{}", domains.names().rust_variant_arg("Event", arm, a)))
            .collect();
        format!("{crate_name}::Event::{snake}({})", call_args.join(", "))
    };
    if is_payload && !ev_args.is_empty() {
        out.push_str(&format!(
            "{pad}let Some(ev) = {ev_ctor} else {{ continue; }};\n"
        ));
    } else {
        out.push_str(&format!("{pad}let ev = {ev_ctor};\n"));
    }
    out.push_str(&format!(
        "{pad}let res = {crate_name}::step(node, ev);\n\
         {pad}cases.push(format!(\"(({{}}, {{}}), {{}})\", fmt_node(node), fmt_event(ev), fmt_node_out(res)));\n"
    ));
    Ok(())
}

fn emit_chunk_footer(out: &mut String, arm: &str) {
    out.push_str(&format!(
        "    let mut v = format!(\n\
             \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
              From Proof Require Import Spec Names.\\n\\\n\
              Import ListNotations.\\n\\\n\
              Open Scope Z_scope.\\n\\\n\
              Local Instance _inst : Constants := {{SPEC_INSTANCE}}.\\n\\n\"\n\
         );\n\
         let mut chunk_names: Vec<String> = Vec::new();\n\
         let mut lemma_names: Vec<String> = Vec::new();\n\
         for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {{\n\
             let name = format!(\"cases_{arm}_{{idx}}\");\n\
             let lemma = format!(\"check_{arm}_{{idx}}\");\n\
             v.push_str(&format!(\"Definition {{name}} : list ((Node * Event) * NodeOut) := [\\n  {{}}\\n].\\n\\n\", chunk.join(\";\\n  \")));\n\
             v.push_str(&format!(\"Lemma {{lemma}} : forallb check_{arm} {{name}} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\\n\"));\n\
             chunk_names.push(name);\n\
             lemma_names.push(lemma);\n\
         }}\n\
         v.push_str(&format!(\"Definition cases_{arm} : list ((Node * Event) * NodeOut) := {{}}.\\n\", if chunk_names.is_empty() {{ \"[]\".to_owned() }} else {{ chunk_names.join(\" ++ \") }}));\n\
         v.push_str(\"Definition cases_{arm}_count : nat := length cases_{arm}.\\n\");\n\
         if lemma_names.is_empty() {{\n\
             v.push_str(\"Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\nProof. reflexivity. Qed.\\n\");\n\
         }} else {{\n\
             let rw = lemma_names.join(\", \");\n\
             v.push_str(&format!(\"Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\nProof. unfold cases_{arm}. repeat rewrite forallb_app. rewrite {{rw}}. reflexivity. Qed.\\n\"));\n\
         }}\n\
         v\n\
         }}\n\n"
    ));
}
