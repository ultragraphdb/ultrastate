// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `src/step.rs` with helper definitions, `init_node`, and the single guardless `step`.

use std::collections::BTreeSet;

use super::expr::LowerCtx;
use super::expr_kind::{helper_fn_name, safe_local_name, ValKind, PROOF_PREFIX};
use super::rust_type_for;
use crate::{AstTerm, CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError};

pub(super) fn emit_step(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let mut out = String::from(
        "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
         //\n\
         // Licensed under the Apache License, Version 2.0 (the \"License\").\n\
         // SPDX-License-Identifier: Apache-2.0\n\
         \n\
         //! State transition function `step`, initializer `init_node`, and reachable helpers.\n\
         \n",
    );
    let mut imports = vec!["Node", "NodeOut", "Event"];
    if shape.init_param().is_some() {
        imports.push("Int");
    }
    if domains.set_width().is_some() {
        imports.push("Set");
    }
    if shape
        .event()
        .variants()
        .iter()
        .any(|v| !v.params().is_empty())
    {
        imports.push("EventCase");
    }
    if domains.max_out_len() > 1 {
        imports.push("OutSeq");
    }
    let mut owned_imports: Vec<String> = imports.into_iter().map(str::to_owned).collect();
    for name in domains.all_records().keys() {
        if name != "Node" {
            owned_imports.push(name.clone());
        }
    }
    for name in domains.all_enums().keys() {
        if name != "Event" {
            owned_imports.push(name.clone());
        }
    }
    for name in domains.all_inductives().keys() {
        if name != "Event" {
            owned_imports.push(name.clone());
            owned_imports.push(format!("{name}Case"));
        }
    }
    for (name, _, _) in super::collect_seq_structs(domains) {
        owned_imports.push(name);
    }
    owned_imports.sort();
    owned_imports.dedup();
    let mut body_out = String::new();
    let helpers = collect_step_helpers(spec, shape, domains);
    for helper in helpers {
        emit_helper(&mut body_out, spec, shape, domains, &helper)?;
    }
    emit_init_node(&mut body_out, spec, shape, domains)?;
    emit_step_fn(&mut body_out, spec, shape, domains)?;
    if has_call(&body_out, "narrow") {
        owned_imports.push("narrow".to_owned());
        owned_imports.sort();
        owned_imports.dedup();
    }
    out.push_str(&format!(
        "use crate::types::{{{}}};\n\n",
        owned_imports.join(", ")
    ));
    if has_call(&body_out, "at_mut") {
        out.push_str("use crate::ops::at_mut;\n\n");
    }
    out.push_str(&body_out);
    Ok(out)
}

fn has_call(source: &str, name: &str) -> bool {
    let needle = format!("{name}(");
    source.match_indices(&needle).any(|(idx, _)| {
        idx == 0
            || !source.as_bytes()[idx - 1].is_ascii_alphanumeric()
                && source.as_bytes()[idx - 1] != b'_'
    })
}

fn collect_step_helpers(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Vec<String> {
    let mut visited = BTreeSet::new();
    let mut stack = Vec::new();
    let mut root_idents = Vec::new();
    shape.init_body().collect_idents(&mut root_idents);
    shape.step_body().collect_idents(&mut root_idents);
    for id in root_idents {
        if let Some(short) = id.strip_prefix(PROOF_PREFIX) {
            if is_emittable_helper(spec, domains, short) && visited.insert(short.to_owned()) {
                stack.push(short.to_owned());
            }
        }
    }
    let mut order = Vec::new();
    while let Some(name) = stack.pop() {
        if let Some(PrintedDef::Definition { body, .. }) = spec.get(&name) {
            let mut sub = Vec::new();
            body.collect_idents(&mut sub);
            for id in sub {
                if let Some(short) = id.strip_prefix(PROOF_PREFIX) {
                    if is_emittable_helper(spec, domains, short) && visited.insert(short.to_owned())
                    {
                        stack.push(short.to_owned());
                    }
                }
            }
        }
        order.push(name);
    }
    order.sort();
    order
}

fn is_emittable_helper(spec: &PrintedSpec, domains: &CoreDomains, short: &str) -> bool {
    if short.ends_with("_eqb")
        || domains.const_ints().contains_key(short)
        || domains.const_bools().contains_key(short)
        || domains
            .all_records()
            .values()
            .any(|fs| fs.iter().any(|(k, _)| k == short))
        || matches!(
            short,
            "InitNode"
                | "Step"
                | "Assumptions"
                | "of_message"
                | "NodeOK"
                | "EventOK"
                | "LocalEventOK"
                | "MessageOK"
        )
    {
        return false;
    }
    let Some(PrintedDef::Definition { ty, .. }) = spec.get(short) else {
        return false;
    };
    !returns_prop(ty)
}

fn returns_prop(ty: &AstTerm) -> bool {
    match ty {
        AstTerm::Sort(s) => s == "Prop",
        AstTerm::Forall { body, .. } => returns_prop(body),
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::App { .. }
        | AstTerm::Fun { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. } => false,
    }
}

fn emit_helper(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    name: &str,
) -> Result<(), RustGenError> {
    let Some(PrintedDef::Definition { body, ty, .. }) = spec.get(name) else {
        return Ok(());
    };
    let mut binders = Vec::new();
    let mut inner = body;
    while let AstTerm::Fun {
        binders: group,
        body: next,
    } = inner
    {
        binders.extend(group.iter().cloned());
        inner = next;
    }
    if binders
        .first()
        .is_some_and(|b| matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants"))
    {
        let _c = binders.remove(0);
    }
    let mut ret_ty_term = ty;
    while let AstTerm::Forall { body: next, .. } = ret_ty_term {
        ret_ty_term = next;
    }
    let ret_rust = val_kind_to_rust_ty(name, &ValKind::from_ast_ty(ret_ty_term, domains), domains)?;
    let mut ctx = LowerCtx::new(spec, shape, domains);
    let mut params = Vec::new();
    for b in &binders {
        let p_rust = safe_local_name(b.name());
        let p_kind = ValKind::from_ast_ty(b.ty(), domains);
        let p_ty = val_kind_to_rust_ty(name, &p_kind, domains)?;
        params.push(format!("{p_rust}: {p_ty}"));
        let _prev = ctx.locals.insert(b.name().to_owned(), (p_rust, p_kind));
    }
    let exp = Some(ValKind::from_ast_ty(ret_ty_term, domains));
    let body_expr = ctx.with_expected(exp).lower(name, inner)?;
    out.push_str(&format!(
        "fn {}({}) -> {ret_rust} {{\n    {body_expr}\n}}\n\n",
        helper_fn_name(name),
        params.join(", ")
    ));
    Ok(())
}

fn val_kind_to_rust_ty(
    place: &str,
    kind: &ValKind,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    match kind {
        ValKind::Int => Ok("i64".to_owned()),
        ValKind::Bool => Ok("bool".to_owned()),
        ValKind::Node => Ok("Node".to_owned()),
        ValKind::NodeOut => Ok("NodeOut".to_owned()),
        ValKind::Domain(d) => Ok(rust_type_for(d, domains)),
        ValKind::Unknown => Err(RustGenError::at(
            place,
            "cannot infer Rust type for helper signature",
        )),
    }
}

fn emit_init_node(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    let mut ctx = LowerCtx::new(spec, shape, domains);
    let sig = if let Some(param) = shape.init_param() {
        let pname = safe_local_name(param.name());
        let _prev = ctx.locals.insert(
            param.name().to_owned(),
            (format!("i64::from({pname})"), ValKind::Int),
        );
        format!("pub fn init_node({pname}: Int) -> Node")
    } else {
        "pub fn init_node() -> Node".to_owned()
    };
    let body = ctx
        .with_expected(Some(ValKind::Node))
        .lower("InitNode", shape.init_body())?;
    out.push_str(&format!(
        "/// Initial node state matching `InitNode`.\n\
         #[must_use]\n\
         {sig} {{\n    {body}\n}}\n\n"
    ));
    Ok(())
}

fn emit_step_fn(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    let node_param = safe_local_name(shape.step_node_param());
    let event_param = safe_local_name(shape.step_event_param());
    let mut ctx = LowerCtx::new(spec, shape, domains);
    let _n = ctx.locals.insert(
        shape.step_node_param().to_owned(),
        (node_param.clone(), ValKind::Node),
    );
    let is_payload_event = shape
        .event()
        .variants()
        .iter()
        .any(|v| !v.params().is_empty());
    let ev_kind = if is_payload_event {
        ValKind::Domain(FieldDomain::Inductive("Event".to_owned()))
    } else {
        ValKind::Domain(FieldDomain::Enum("Event".to_owned()))
    };
    let _e = ctx.locals.insert(
        shape.step_event_param().to_owned(),
        (event_param.clone(), ev_kind),
    );
    let AstTerm::Match { branches, .. } = shape.step_body() else {
        return Err(RustGenError::at(
            "Step",
            "`Step` body must be a single `match` on its `Event` parameter",
        ));
    };
    let mut arms = Vec::with_capacity(branches.len());
    for br in branches {
        arms.push(emit_step_arm(&ctx, domains, is_payload_event, br)?);
    }
    out.push_str(&format!(
        "/// Transition function matching `Step` (single guardless `match` on `Event`).\n\
         #[must_use]\n\
         pub fn step({node_param}: Node, {event_param}: Event) -> NodeOut {{\n\
             match {event_param} {{\n{}\n    }}\n}}\n",
        arms.join("\n")
    ));
    Ok(())
}

fn emit_step_arm(
    ctx: &LowerCtx<'_>,
    domains: &CoreDomains,
    is_payload_event: bool,
    br: &crate::MatchBranch,
) -> Result<String, RustGenError> {
    let ctor = br
        .constructor()
        .strip_prefix(PROOF_PREFIX)
        .unwrap_or(br.constructor());
    let rv = domains.names().rust_variant("Event", ctor);
    if !is_payload_event {
        let body = ctx
            .with_expected(Some(ValKind::NodeOut))
            .lower("Step", br.body())?;
        return Ok(format!("        Event::{rv} => {body},"));
    }
    let mut br_ctx = ctx.with_expected(Some(ValKind::NodeOut));
    let arg_doms = domains.event_args(ctor).unwrap_or(&[]);
    let mut pat_fields = Vec::new();
    for (bname, (pname, pdom)) in br.binders().iter().zip(arg_doms) {
        let ra = domains.names().rust_variant_arg("Event", ctor, pname);
        if bname == "_" {
            pat_fields.push(format!("{ra}: _"));
        } else {
            let local = safe_local_name(bname);
            pat_fields.push(format!("{ra}: {local}"));
            let access = if matches!(pdom, FieldDomain::IntRange { .. }) {
                format!("i64::from({local})")
            } else {
                local
            };
            let _prev = br_ctx
                .locals
                .insert(bname.clone(), (access, ValKind::Domain(pdom.clone())));
        }
    }
    let body = br_ctx.lower("Step", br.body())?;
    if pat_fields.is_empty() {
        Ok(format!("        Event(EventCase::{rv}) => {body},"))
    } else {
        Ok(format!(
            "        Event(EventCase::{rv} {{ {} }}) => {body},",
            pat_fields.join(", ")
        ))
    }
}
