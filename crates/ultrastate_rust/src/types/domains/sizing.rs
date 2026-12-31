// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Computes integer/set widths, `of_message` event domains, and `InitNode` parameter domain.

use std::collections::BTreeMap;

use super::conjuncts::{match_eq_bool, parse_predicate_fields, TargetMode};
use super::eval::ConstEnv;
use super::names::RustNames;
use super::out_len::infer_max_out_len;
use super::widths::{compute_widths, infer_init_param_domain};
use super::{CoreDomains, FieldDomain, VariantDomains};
use crate::{
    AstTerm, CoreList, CoreShape, PrintedDef, PrintedInductive, PrintedRecord, PrintedSpec,
    RustGenError,
};

const BOOL_TYPE: &str = "Corelib.Init.Datatypes.bool";
const PROOF_PREFIX: &str = "Proof.Spec.";

pub(super) fn build_domains(
    spec: &PrintedSpec,
    shape: &CoreShape,
    core_list: &CoreList,
) -> Result<CoreDomains, RustGenError> {
    let env = ConstEnv::new(spec, shape, core_list)?;
    let names = RustNames::build(spec, shape)?;

    let mut enum_variants = BTreeMap::new();
    let mut inductive_variants = BTreeMap::new();
    let mut record_fields = BTreeMap::new();
    let mut opt_records = BTreeMap::new();

    for (name, def) in spec.iter() {
        if name == "Constants" || name == "NodeOut" {
            continue;
        }
        match def {
            PrintedDef::Inductive(ind) if ind.variants().iter().all(|v| v.params().is_empty()) => {
                let vars = ind.variants().iter().map(|v| v.name().to_owned()).collect();
                let _prev = enum_variants.insert(name.to_owned(), vars);
            }
            PrintedDef::Inductive(ind) if name != "Event" => {
                let parsed = parse_inductive_domains(spec, &env, ind, &format!("{name}OK"), None)?;
                let _prev = inductive_variants.insert(name.to_owned(), parsed);
            }
            PrintedDef::Record(record) => {
                let (parsed, opt) = parse_record_domains(spec, &env, record)?;
                let _prev_rec = record_fields.insert(name.to_owned(), parsed);
                if let Some(opt_dom) = opt {
                    let _prev_opt = opt_records.insert(name.to_owned(), opt_dom);
                }
            }
            PrintedDef::Inductive(_) | PrintedDef::Definition { .. } => {}
        }
    }

    let event_domains = build_event_domains(spec, &env, shape)?;
    let (int_width, set_width) =
        compute_widths(&record_fields, &inductive_variants, &event_domains)?;
    let max_out_len = infer_max_out_len(spec, &env, shape)?;
    let init_param_domain = infer_init_param_domain(shape, &record_fields)?;

    Ok(CoreDomains {
        const_ints: env.ints().clone(),
        const_bools: env.bools().clone(),
        record_fields,
        opt_records,
        enum_variants,
        inductive_variants,
        event_domains,
        int_width,
        set_width,
        max_out_len,
        init_param_domain,
        names,
    })
}

type RecordDomainResult = (Vec<(String, FieldDomain)>, Option<FieldDomain>);

fn parse_record_domains(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    record: &PrintedRecord,
) -> Result<RecordDomainResult, RustGenError> {
    let ok_name = format!("{}OK", record.name());
    let Some(PrintedDef::Definition { body, .. }) = spec.get(&ok_name) else {
        return Err(RustGenError::at(
            record.name(),
            format!("the specification defines no `{ok_name}`"),
        ));
    };
    let (_, inner) = peel_pred_fun(body);
    let self_var = pred_self_var(body);
    let hints = record_elem_hints(spec, record);
    let parsed = parse_predicate_fields(
        spec,
        env,
        record.name(),
        TargetMode::Record(&self_var),
        inner,
        &hints,
    )?;
    if let Some(opt) = parsed.get("__opt_record__") {
        let fields = parse_opt_record_fields(spec, env, record, inner, &self_var, &hints)?;
        return Ok((fields, Some(opt.clone())));
    }
    check_known_record_fields(record, &parsed)?;
    Ok((collect_record_fields(spec, record, &parsed)?, None))
}

fn parse_opt_record_fields(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    record: &PrintedRecord,
    body: &AstTerm,
    self_var: &str,
    hints: &BTreeMap<String, FieldDomain>,
) -> Result<Vec<(String, FieldDomain)>, RustGenError> {
    let mut conjuncts = Vec::new();
    flatten_and_local(body, &mut conjuncts);
    for c in conjuncts {
        if let AstTerm::Forall {
            binders,
            body: inner,
        } = c
        {
            if let [b] = binders.as_slice() {
                if match_eq_bool(b.ty(), self_var, true).is_some() {
                    let parsed = parse_predicate_fields(
                        spec,
                        env,
                        record.name(),
                        TargetMode::Record(self_var),
                        inner,
                        hints,
                    )?;
                    check_known_record_fields(record, &parsed)?;
                    return collect_record_fields(spec, record, &parsed);
                }
            }
        }
    }
    Err(RustGenError::at(
        record.name(),
        "absent-record predicate lacks positive branch",
    ))
}

fn check_known_record_fields(
    record: &PrintedRecord,
    parsed: &BTreeMap<String, FieldDomain>,
) -> Result<(), RustGenError> {
    for key in parsed.keys() {
        if !record.fields().iter().any(|f| f.name() == key) {
            return Err(RustGenError::at(
                record.name(),
                format!("domain conjunct names unknown field `{key}`"),
            ));
        }
    }
    Ok(())
}

fn collect_record_fields(
    spec: &PrintedSpec,
    record: &PrintedRecord,
    parsed: &BTreeMap<String, FieldDomain>,
) -> Result<Vec<(String, FieldDomain)>, RustGenError> {
    let mut out = Vec::with_capacity(record.fields().len());
    for field in record.fields() {
        let dom = if let Some(d) = parsed.get(field.name()) {
            d.clone()
        } else if let Some(implicit) = implicit_domain(spec, field.ty()) {
            implicit
        } else {
            return Err(RustGenError::at(
                record.name(),
                format!(
                    "the field `{}` has no domain: the type is unsized",
                    field.name()
                ),
            ));
        };
        out.push((field.name().to_owned(), dom));
    }
    Ok(out)
}

fn record_elem_hints(spec: &PrintedSpec, record: &PrintedRecord) -> BTreeMap<String, FieldDomain> {
    let mut hints = BTreeMap::new();
    for field in record.fields() {
        if let Some(dom) = list_elem_implicit_domain(spec, field.ty()) {
            let _prev = hints.insert(field.name().to_owned(), dom);
        }
    }
    hints
}

fn build_event_domains(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    shape: &CoreShape,
) -> Result<BTreeMap<String, Vec<(String, FieldDomain)>>, RustGenError> {
    if !shape.is_cluster() {
        let parsed = parse_inductive_domains(spec, env, shape.event(), "EventOK", None)?;
        return Ok(parsed.into_iter().collect());
    }
    let arrival_events: std::collections::BTreeSet<&str> =
        shape.event_map().values().map(String::as_str).collect();
    let local_parsed = parse_inductive_domains(
        spec,
        env,
        shape.event(),
        "LocalEventOK",
        Some(&arrival_events),
    )?;
    let mut map: BTreeMap<String, Vec<(String, FieldDomain)>> = local_parsed.into_iter().collect();
    if let Some(msg) = shape.message() {
        let msg_parsed = parse_inductive_domains(spec, env, msg, "MessageOK", None)?;
        for (msg_ctor, args) in msg_parsed {
            let Some(ev_ctor) = shape.event_map().get(&msg_ctor) else {
                continue;
            };
            let _prev = map.insert(ev_ctor.clone(), args);
        }
    }
    Ok(map)
}

fn parse_inductive_domains(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    ind: &PrintedInductive,
    pred_name: &str,
    arrival_events: Option<&std::collections::BTreeSet<&str>>,
) -> Result<VariantDomains, RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = spec.get(pred_name) else {
        return Err(RustGenError::at(
            pred_name,
            format!("the specification defines no `{pred_name}`"),
        ));
    };
    let (_, inner) = peel_pred_fun(body);
    if matches!(inner, AstTerm::Ident(n) if n == "Corelib.Init.Logic.True")
        && ind.variants().iter().all(|v| v.params().is_empty())
    {
        return Ok(ind
            .variants()
            .iter()
            .map(|v| (v.name().to_owned(), Vec::new()))
            .collect());
    }
    let AstTerm::Match { branches, .. } = inner else {
        return Err(RustGenError::at(
            pred_name,
            format!("`{pred_name}` must be a `match` on `{}`", ind.name()),
        ));
    };
    let mut out = Vec::new();
    for variant in ind.variants() {
        if let Some(arg_doms) =
            parse_variant_branch(spec, env, pred_name, branches, variant, arrival_events)?
        {
            out.push((variant.name().to_owned(), arg_doms));
        }
    }
    Ok(out)
}

fn parse_variant_branch(
    spec: &PrintedSpec,
    env: &ConstEnv<'_>,
    pred_name: &str,
    branches: &[crate::MatchBranch],
    variant: &crate::PrintedVariant,
    arrival_events: Option<&std::collections::BTreeSet<&str>>,
) -> Result<Option<Vec<(String, FieldDomain)>>, RustGenError> {
    let branch = branches
        .iter()
        .find(|b| short_of(b.constructor()) == variant.name())
        .or_else(|| branches.iter().find(|b| b.constructor() == "_"));
    let Some(branch) = branch else {
        return Err(RustGenError::at(
            pred_name,
            format!("missing branch for `{}`", variant.name()),
        ));
    };
    let is_false = matches!(branch.body(), AstTerm::Ident(n) if n == "Corelib.Init.Logic.False");
    if pred_name == "LocalEventOK" && is_false {
        return Ok(None);
    }
    if arrival_events.is_some_and(|arr| arr.contains(variant.name())) {
        return Err(RustGenError::at(
            pred_name,
            format!(
                "arrival event `{}` must be `False` in `LocalEventOK`",
                variant.name()
            ),
        ));
    }
    if branch.binders().len() != variant.params().len() {
        return Err(RustGenError::at(
            pred_name,
            format!(
                "branch `{}` binds {} arguments, expected {}",
                variant.name(),
                branch.binders().len(),
                variant.params().len()
            ),
        ));
    }
    let mut hints = BTreeMap::new();
    for (binder, param_ty) in branch.binders().iter().zip(variant.params()) {
        if let Some(dom) = list_elem_implicit_domain(spec, param_ty.ty()) {
            let _prev = hints.insert(binder.clone(), dom);
        }
    }
    let parsed = parse_predicate_fields(
        spec,
        env,
        pred_name,
        TargetMode::Binders(branch.binders()),
        branch.body(),
        &hints,
    )?;
    let mut arg_doms = Vec::with_capacity(variant.params().len());
    for (binder, param_ty) in branch.binders().iter().zip(variant.params()) {
        let dom = if let Some(d) = parsed.get(binder) {
            d.clone()
        } else if let Some(implicit) = implicit_domain(spec, param_ty.ty()) {
            implicit
        } else {
            return Err(RustGenError::at(
                pred_name,
                format!(
                    "the field `{}` has no domain: the type is unsized",
                    param_ty.name()
                ),
            ));
        };
        arg_doms.push((param_ty.name().to_owned(), dom));
    }
    Ok(Some(arg_doms))
}

fn list_elem_implicit_domain(spec: &PrintedSpec, ty: &AstTerm) -> Option<FieldDomain> {
    let AstTerm::App { head, args, .. } = ty else {
        return None;
    };
    let (AstTerm::Ident(list_name), [elem_arg]) = (head.as_ref(), args.as_slice()) else {
        return None;
    };
    if list_name != "Corelib.Init.Datatypes.list" {
        return None;
    }
    implicit_domain(spec, elem_arg.term())
}

fn implicit_domain(spec: &PrintedSpec, ty: &AstTerm) -> Option<FieldDomain> {
    let AstTerm::Ident(name) = ty else {
        return None;
    };
    if name == BOOL_TYPE {
        return Some(FieldDomain::Bool);
    }
    if let Some(short) = name.strip_prefix(PROOF_PREFIX) {
        if let Some(PrintedDef::Inductive(ind)) = spec.get(short) {
            if ind.variants().iter().all(|v| v.params().is_empty()) {
                return Some(FieldDomain::Enum(short.to_owned()));
            }
        }
    }
    None
}

fn peel_pred_fun(mut term: &AstTerm) -> (usize, &AstTerm) {
    let mut n = 0usize;
    while let AstTerm::Fun { binders, body } = term {
        n += binders.len();
        term = body;
    }
    (n, term)
}

fn pred_self_var(term: &AstTerm) -> String {
    let mut cur = term;
    let mut last = String::from("s");
    while let AstTerm::Fun { binders, body } = cur {
        if let Some(b) = binders.last() {
            last = b.name().to_owned();
        }
        cur = body;
    }
    last
}

fn flatten_and_local<'a>(term: &'a AstTerm, out: &mut Vec<&'a AstTerm>) {
    if let AstTerm::App { head, args, .. } = term {
        if matches!(head.as_ref(), AstTerm::Ident(n) if n == "Corelib.Init.Logic.and") {
            if let [a, b] = args.as_slice() {
                flatten_and_local(a.term(), out);
                flatten_and_local(b.term(), out);
                return;
            }
        }
    }
    out.push(term);
}

fn short_of(qname: &str) -> &str {
    qname.rsplit('.').next().unwrap_or(qname)
}
