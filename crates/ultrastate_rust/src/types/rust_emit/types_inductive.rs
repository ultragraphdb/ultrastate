// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits payload inductives (`Event`, `Message`, custom inductives), `of_message`, and `NodeOut`.

use std::collections::BTreeMap;

use super::types::{derive_attr, emit_seq_struct};
use super::{fill_expr_for, rust_type_for};
use crate::{CoreDomains, CoreShape, FieldDomain, PrintedInductive, RustGenError};

pub(super) fn emit_inductives(
    out: &mut String,
    shape: &CoreShape,
    domains: &CoreDomains,
    derive_ord: bool,
) -> Result<(), RustGenError> {
    for (name, variants) in domains.all_inductives() {
        emit_payload_inductive(out, name, variants, domains, None, derive_ord);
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
                    RustGenError::at("Event", format!("missing domain for `{}`", v.name()))
                })?
                .to_vec();
            ev_vars.push((v.name().to_owned(), args));
        }
        emit_payload_inductive(
            out,
            "Event",
            &ev_vars,
            domains,
            shape.message().map(|m| (m, shape.event_map())),
            derive_ord,
        );
    }
    Ok(())
}

fn emit_payload_inductive(
    out: &mut String,
    name: &str,
    variants: &[(String, Vec<(String, FieldDomain)>)],
    domains: &CoreDomains,
    of_msg: Option<(&PrintedInductive, &BTreeMap<String, String>)>,
    derive_ord: bool,
) {
    let derive = derive_attr(derive_ord);
    out.push_str(&format!(
        "/// Variant enum backing [`{name}`].\n\
         {derive}\n\
         pub enum {name}Case {{\n"
    ));
    for (vname, args) in variants {
        let rv = domains.names().rust_variant(name, vname);
        if args.is_empty() {
            out.push_str(&format!("    /// Variant `{vname}`.\n    {rv},\n"));
        } else {
            let fields: Vec<String> = args
                .iter()
                .map(|(a, d)| {
                    format!(
                        "        /// Field `{a}`.\n        {}: {},",
                        domains.names().rust_variant_arg(name, vname, a),
                        rust_type_for(d, domains)
                    )
                })
                .collect();
            out.push_str(&format!(
                "    /// Variant `{vname}`.\n    {rv} {{\n{}\n    }},\n",
                fields.join("\n")
            ));
        }
    }
    out.push_str(&format!(
        "}}\n\n\
         /// Payload inductive `{name}`.\n\
         {derive}\n\
         pub struct {name}(pub(crate) {name}Case);\n\n\
         impl {name} {{\n\
             /// Returns the inner variant.\n\
             #[must_use]\n\
             pub const fn case(&self) -> {name}Case {{ self.0 }}\n\n"
    ));
    if let Some((first_v, first_args)) = variants.first() {
        let rv = domains.names().rust_variant(name, first_v);
        if first_args.is_empty() {
            out.push_str(&format!(
                "    /// Canonical filler value.\n    pub const FILL: Self = Self({name}Case::{rv});\n\n"
            ));
        } else {
            let fields: Vec<String> = first_args
                .iter()
                .map(|(a, d)| {
                    format!(
                        "{}: {}",
                        domains.names().rust_variant_arg(name, first_v, a),
                        fill_expr_for(d, domains)
                    )
                })
                .collect();
            out.push_str(&format!(
                "    /// Canonical filler value.\n    pub const FILL: Self = Self({name}Case::{rv} {{ {} }});\n\n",
                fields.join(", ")
            ));
        }
    }
    for (vname, args) in variants {
        emit_inductive_ctor(out, name, vname, args, domains);
    }
    if let Some((msg, map)) = of_msg {
        emit_of_message_impl(out, msg, map, variants, domains);
    }
    out.push_str("}\n\n");
}

fn emit_inductive_ctor(
    out: &mut String,
    name: &str,
    vname: &str,
    args: &[(String, FieldDomain)],
    domains: &CoreDomains,
) {
    let rv = domains.names().rust_variant(name, vname);
    let ctor_fn = crate::to_snake_case(vname);
    if args.is_empty() {
        out.push_str(&format!(
            "    /// Constructs `{vname}`.\n\
             #[must_use]\n\
             pub const fn {ctor_fn}() -> Self {{ Self({name}Case::{rv}) }}\n\n"
        ));
        return;
    }
    let params: Vec<String> = args
        .iter()
        .map(|(a, d)| {
            format!(
                "{}: {}",
                domains.names().rust_variant_arg(name, vname, a),
                rust_type_for(d, domains)
            )
        })
        .collect();
    let names: Vec<String> = args
        .iter()
        .map(|(a, _)| domains.names().rust_variant_arg(name, vname, a))
        .collect();
    out.push_str(&format!(
        "    /// Checked constructor for `{vname}`.\n\
         #[must_use]\n\
         pub fn {ctor_fn}({}) -> Option<Self> {{\n",
        params.join(", ")
    ));
    for (a, d) in args {
        let ra = domains.names().rust_variant_arg(name, vname, a);
        if let Some(cond) = domain_check_expr(&ra, d) {
            out.push_str(&format!("        if !({cond}) {{ return None; }}\n"));
        }
    }
    out.push_str(&format!(
        "        Some(Self({name}Case::{rv} {{ {} }}))\n    }}\n\n",
        names.join(", ")
    ));
}

fn emit_of_message_impl(
    out: &mut String,
    msg: &PrintedInductive,
    map: &BTreeMap<String, String>,
    variants: &[(String, Vec<(String, FieldDomain)>)],
    domains: &CoreDomains,
) {
    out.push_str(
        "    /// Converts an arriving `Message` into its `Event`.\n\
         #[must_use]\n\
         pub const fn of_message(m: Message) -> Self {\n\
             match m.case() {\n",
    );
    for mv in msg.variants() {
        let Some(ev_name) = map.get(mv.name()) else {
            continue;
        };
        let rm = domains.names().rust_variant("Message", mv.name());
        let re = domains.names().rust_variant("Event", ev_name);
        if mv.params().is_empty() {
            out.push_str(&format!(
                "            MessageCase::{rm} => Self(EventCase::{re}),\n"
            ));
        } else {
            let binds: Vec<String> = mv
                .params()
                .iter()
                .map(|p| {
                    domains
                        .names()
                        .rust_variant_arg("Message", mv.name(), p.name())
                })
                .collect();
            let ev_var = variants.iter().find(|(n, _)| n == ev_name);
            let assigns: Vec<String> = ev_var
                .into_iter()
                .flat_map(|(_, eargs)| eargs.iter().zip(binds.iter()))
                .map(|((ea, _), src)| {
                    let ea_rf = domains.names().rust_variant_arg("Event", ev_name, ea);
                    if ea_rf == *src {
                        src.clone()
                    } else {
                        format!("{ea_rf}: {src}")
                    }
                })
                .collect();
            out.push_str(&format!(
                "            MessageCase::{rm} {{ {} }} => Self(EventCase::{re} {{ {} }}),\n",
                binds.join(", "),
                assigns.join(", ")
            ));
        }
    }
    out.push_str("        }\n    }\n\n");
}

pub(super) fn emit_node_out(
    out: &mut String,
    shape: &CoreShape,
    domains: &CoreDomains,
    derive_ord: bool,
) {
    let derive = derive_attr(derive_ord);
    let elem_ty = shape.out_elem_type();
    if domains.max_out_len() <= 1 {
        out.push_str(&format!(
            "/// Output of one step.\n\
             {derive}\n\
             pub struct NodeOut {{\n\
                 pub(crate) node: Node,\n\
                 pub(crate) out: Option<{elem_ty}>,\n\
             }}\n\n\
             impl NodeOut {{\n\
                 /// Next node state.\n\
                 #[must_use]\n\
                 pub const fn node(&self) -> Node {{ self.node }}\n\n\
                 /// Optional output item.\n\
                 #[must_use]\n\
                 pub const fn out(&self) -> Option<{elem_ty}> {{ self.out }}\n\
             }}\n"
        ));
    } else {
        let cap = domains.max_out_len();
        let fill = format!("{elem_ty}::FILL");
        emit_seq_struct(out, "OutSeq", elem_ty, cap, &fill, derive_ord);
        out.push_str(&format!(
            "/// Output of one step.\n\
             {derive}\n\
             pub struct NodeOut {{\n\
                 pub(crate) node: Node,\n\
                 pub(crate) out: OutSeq,\n\
             }}\n\n\
             impl NodeOut {{\n\
                 /// Next node state.\n\
                 #[must_use]\n\
                 pub const fn node(&self) -> Node {{ self.node }}\n\n\
                 /// Emitted outputs.\n\
                 #[must_use]\n\
                 pub const fn out(&self) -> OutSeq {{ self.out }}\n\
             }}\n"
        ));
    }
}

pub(super) fn domain_check_expr(var: &str, dom: &FieldDomain) -> Option<String> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let base = format!("({lo}..={hi}).contains(&{var})");
            match extra {
                Some(c) => Some(format!("{base} || {var} == {c}")),
                None => Some(base),
            }
        }
        FieldDomain::Set { lo, hi } => {
            let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            Some(format!("Set::try_new({var}.bits(), {w}).is_some()"))
        }
        FieldDomain::Set2D {
            inner_lo, inner_hi, ..
        } => {
            let iw = usize::try_from((inner_hi - inner_lo + 1).max(0)).unwrap_or(0);
            Some(format!(
                "{var}.iter().all(|&x| Set::try_new(x.bits(), {iw}).is_some())"
            ))
        }
        FieldDomain::Fun { value, .. } | FieldDomain::Table { elem: value, .. } => {
            domain_check_expr("x", value).map(|inner| format!("{var}.iter().all(|&x| {inner})"))
        }
        FieldDomain::Seq { elem, .. } => domain_check_expr("x", elem)
            .map(|inner| format!("{var}.as_slice().iter().all(|&x| {inner})")),
        FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::OptRecord { .. } => None,
    }
}
